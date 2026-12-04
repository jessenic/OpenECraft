# Images of the OpenECraft parts server, project server, web editor and website, built
# from the repository root:
#
#   docker build -f installer/docker/Dockerfile --target parts-server -t openecraft-parts-server .
#   docker build -f installer/docker/Dockerfile --target project-server -t openecraft-project-server .
#   docker build -f installer/docker/Dockerfile --target editor-web -t openecraft-web .
#   docker build -f installer/docker/Dockerfile --target website -t openecraft-website .
#
# CI builds them on every push and publishes them to ghcr.io/<owner>/openecraft-parts-server,
# ghcr.io/<owner>/openecraft-project-server, ghcr.io/<owner>/openecraft-web and
# ghcr.io/<owner>/openecraft-website on master and for release tags (docs/installation.md). The Rust version is the one pinned in
# .github/workflows/ci.yml, cargo-about and trunk the ones of the installer scripts and
# the job `web` (docs/releasing.md).
#
# The stages `build`, `web-compressed` and `website-build` compile the programs and the
# pages. CI compiles them once in its jobs `build-linux` and `web` and replaces these
# stages with a folder of their files (named build contexts), laid out as the stages
# leave them: out/ (the servers and THIRD-PARTY-LICENSES.html), web/editor/,
# web/website/ and web/website-editor/ (compressed):
#
#   docker buildx build --build-context build=<folder> --build-context web-compressed=<folder> \
#       --build-context website-build=<folder> -f installer/docker/Dockerfile --target website .

ARG RUST_VERSION=1.97.0
ARG NGINX_VERSION=1.28

FROM rust:${RUST_VERSION}-bookworm AS tools
RUN cargo install cargo-about@0.9.3 --locked --features cli

FROM rust:${RUST_VERSION}-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p openecraft-parts-server -p openecraft-project-server \
    && mkdir /out \
    && cp target/release/openecraft-parts-server target/release/openecraft-project-server /out/
# The third-party licenses of the whole workspace, as in every other package.
COPY --from=tools /usr/local/cargo/bin/cargo-about /usr/local/cargo/bin/
RUN cargo fetch --locked \
    && cargo about generate --fail -c installer/about.toml -o /out/THIRD-PARTY-LICENSES.html installer/about.hbs

# ca-certificates for sign-in with LDAP directories over TLS. Both servers run as the
# user openecraft and keep their data in the volume /data.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 1000 --user-group --no-create-home --home-dir /data openecraft \
    && install -d -o openecraft -g openecraft /data
COPY LICENSE-MIT LICENSE-APACHE /usr/share/doc/openecraft/
COPY --from=build /out/THIRD-PARTY-LICENSES.html /usr/share/doc/openecraft/
WORKDIR /data
VOLUME /data
USER openecraft

# Data portal: parts-db.sqlite and parts-db.sqlite.access.json in /data. The settings
# come from the configuration file below (mount your own there, or give options on the
# command line: `docker run … openecraft-parts-server --install-catalogs all`); the
# administrator token is read from OPENECRAFT_TOKEN, the legal notice of the operator
# shown by the web page from the variables OPENECRAFT_LEGAL_… (docs/parts-server.md).
FROM runtime AS parts-server
COPY --from=build /out/openecraft-parts-server /usr/local/bin/
COPY installer/docker/parts-server.toml /etc/openecraft/parts-server.toml
ENV OPENECRAFT_PARTS_SERVER_CONFIG=/etc/openecraft/parts-server.toml
EXPOSE 8090
ENTRYPOINT ["openecraft-parts-server"]

# Project server: the project files, users.json and access.json in /data; the access
# token is read from OPENECRAFT_PROJECT_TOKEN, the legal notice of the operator shown by
# the web page from the variables OPENECRAFT_LEGAL_… (docs/project-server.md).
FROM runtime AS project-server
COPY --from=build /out/openecraft-project-server /usr/local/bin/
COPY installer/docker/project-server.toml /etc/openecraft/project-server.toml
ENV OPENECRAFT_PROJECT_SERVER_CONFIG=/etc/openecraft/project-server.toml
EXPOSE 8091
ENTRYPOINT ["openecraft-project-server"]

# The web editor: the release build of trunk (as in the job `web`), with the license
# files next to the page (installer/web/licenses.sh, run by trunk).
FROM tools AS web-build
RUN apt-get update \
    && apt-get install -y --no-install-recommends brotli \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown \
    && cargo install trunk@0.22.1 --locked
WORKDIR /src
COPY . .
RUN cargo fetch --locked \
    && cd openecraft \
    && trunk build --release

# The WebAssembly, its script and the other big texts get compressed copies beside
# them (compress.sh), which nginx sends as they are (editor-web.conf) instead of
# compressing 30 MB for every visitor.
FROM web-build AS web-compressed
RUN sh installer/docker/compress.sh /src/openecraft/dist \
    && mkdir /web \
    && mv /src/openecraft/dist /web/editor

# Static files served by nginx as an unprivileged user on port 8080. The page reaches the
# parts and project servers from the browser: give their addresses in the editor (the
# servers allow requests from every origin). The legal notice of the operator (Help >
# Legal and privacy; an empty OPENECRAFT_LEGAL_NAME: none) is set with the variables
# below: the image writes config.js from them at every start. OPENECRAFT_SITE_URL is
# the public address of the editor (https://…/) for search engines and link previews:
# with it the image writes the canonical address and the preview image into the page
# and names a sitemap in robots.txt (website-site.sh, as for the website).
# OPENECRAFT_BASE_PATH (/editor) is a path the editor is also served under, for a reverse
# proxy that sends the whole address on, such as a Cloudflare Tunnel (editor-web-base.sh).
FROM nginxinc/nginx-unprivileged:${NGINX_VERSION}-alpine AS editor-web
ENV OPENECRAFT_SITE_URL= \
    OPENECRAFT_BASE_PATH= \
    OPENECRAFT_PARTS_SERVER_URL= \
    OPENECRAFT_PROJECT_SERVER_URL= \
    OPENECRAFT_LEGAL_NAME= \
    OPENECRAFT_LEGAL_ADDRESS= \
    OPENECRAFT_LEGAL_EMAIL= \
    OPENECRAFT_LEGAL_PHONE= \
    OPENECRAFT_LEGAL_REPRESENTATIVE= \
    OPENECRAFT_LEGAL_REGISTER= \
    OPENECRAFT_LEGAL_VAT_ID= \
    OPENECRAFT_LEGAL_RESPONSIBLE= \
    OPENECRAFT_LEGAL_TEXT= \
    OPENECRAFT_LEGAL_PRIVACY=
COPY installer/docker/editor-web.conf /etc/nginx/conf.d/default.conf
COPY --chmod=0755 installer/docker/website-config.sh /docker-entrypoint.d/40-openecraft-website-config.sh
COPY --chmod=0755 installer/docker/website-site.sh /docker-entrypoint.d/41-openecraft-website-site.sh
COPY --chmod=0755 installer/docker/editor-web-base.sh /docker-entrypoint.d/42-openecraft-base-path.sh
COPY --from=web-compressed /web/editor/ /usr/share/nginx/html/
EXPOSE 8080

# The website (website/, docs/website.md): the page with its live demos, and the web
# editor built once more with relative addresses for the folder /editor/ beside it.
# The WebAssembly, the scripts and the other big texts get compressed copies beside
# them (compress.sh), which nginx sends as they are (website.conf) instead of
# compressing 40 MB for every visitor; config.js is written at every start.
# The screen recording of the first screen is an asset of the release `website-media`
# (installer/web/tour.sh; an empty OPENECRAFT_TOUR_URL builds the site without it).
# OPENECRAFT_PAGES_URL is the address of pages.tsv of the site that is online
# (https://…/pages.tsv; installer/web/pages.sh): the build takes the days its pages
# last changed from it, for the sitemap. Empty: the sitemap names no days.
FROM web-build AS website-build
ARG OPENECRAFT_TOUR_URL=https://github.com/nilres/OpenECraft/releases/download/website-media
ARG OPENECRAFT_PAGES_URL=
RUN OPENECRAFT_TOUR_URL="$OPENECRAFT_TOUR_URL" sh installer/web/tour.sh \
    && OPENECRAFT_PAGES_URL="$OPENECRAFT_PAGES_URL" sh installer/web/pages.sh \
    && cd website \
    && trunk build --release \
    && cd ../openecraft \
    && trunk build --release --public-url ./ --dist /src/target/website-editor \
    && cd .. \
    && sh installer/docker/compress.sh /src/website/dist /src/target/website-editor \
    && mkdir /web \
    && mv /src/website/dist /web/website \
    && mv /src/target/website-editor /web/website-editor

# Static files served by nginx as an unprivileged user on port 8080: the website at /,
# the web editor at /editor/. Where the links of the page lead and the legal notice
# of the operator are set with the variables below (website/config.js; an empty link
# takes the address named there, an empty OPENECRAFT_LEGAL_NAME hides the notice), the
# public address of the site for search engines and link previews with
# OPENECRAFT_SITE_URL: the image writes the settings of the page, the parts that need
# the address and its nginx site at every start. The stars and the contributors of the
# repository on the first screen start with the numbers the image was built with
# (build arguments OPENECRAFT_STARS and OPENECRAFT_CONTRIBUTORS, given by CI; 0: not
# shown); the image asks GitHub for them at every start and then every
# OPENECRAFT_NUMBERS_INTERVAL seconds (website-numbers.sh; 0: never). The videos of the
# page /videos/ are those of the YouTube channel OPENECRAFT_VIDEOS_CHANNEL (its id;
# empty: none), whose feed and pictures the image fetches at every start and then every
# OPENECRAFT_VIDEOS_INTERVAL seconds (website-videos.sh; four times a day, 0: never).
# With a key in OPENECRAFT_INDEXNOW_KEY it tells search engines of the pages that
# changed with its build (website-indexnow.sh; empty: nothing is sent).
FROM nginxinc/nginx-unprivileged:${NGINX_VERSION}-alpine AS website
ENV OPENECRAFT_SITE_URL= \
    OPENECRAFT_INDEXNOW_KEY= \
    OPENECRAFT_EDITOR_URL=editor/ \
    OPENECRAFT_REPOSITORY_URL=https://github.com/nilres/OpenECraft \
    OPENECRAFT_DOWNLOADS_URL= \
    OPENECRAFT_DOCUMENTATION_URL= \
    OPENECRAFT_ISSUES_URL= \
    OPENECRAFT_COMMUNITY_URL=https://discord.gg/hC4FRJt2fk \
    OPENECRAFT_VIDEOS_URL=https://www.youtube.com/@OpenECraft \
    OPENECRAFT_VIDEOS_CHANNEL=UCyqRmnEuKZZSQcZ8HSqmewA \
    OPENECRAFT_VIDEOS_INTERVAL=21600 \
    OPENECRAFT_PARTS_SERVER_URL= \
    OPENECRAFT_PROJECT_SERVER_URL= \
    OPENECRAFT_LEGAL_NAME= \
    OPENECRAFT_LEGAL_ADDRESS= \
    OPENECRAFT_LEGAL_EMAIL= \
    OPENECRAFT_LEGAL_PHONE= \
    OPENECRAFT_LEGAL_REPRESENTATIVE= \
    OPENECRAFT_LEGAL_REGISTER= \
    OPENECRAFT_LEGAL_VAT_ID= \
    OPENECRAFT_LEGAL_RESPONSIBLE= \
    OPENECRAFT_LEGAL_TEXT= \
    OPENECRAFT_LEGAL_PRIVACY=
COPY installer/docker/website.conf /etc/nginx/templates/default.conf.template
COPY --chmod=0755 installer/docker/website-config.sh /docker-entrypoint.d/40-openecraft-website-config.sh
COPY --chmod=0755 installer/docker/website-site.sh /docker-entrypoint.d/41-openecraft-website-site.sh
COPY --chmod=0755 installer/docker/website-numbers.sh /docker-entrypoint.d/42-openecraft-website-numbers.sh
COPY --chmod=0755 installer/docker/website-videos.sh /docker-entrypoint.d/43-openecraft-website-videos.sh
COPY --chmod=0755 installer/docker/website-indexnow.sh /docker-entrypoint.d/44-openecraft-website-indexnow.sh
COPY --from=website-build /web/website/ /usr/share/nginx/html/
COPY --from=website-build /web/website-editor/ /usr/share/nginx/html/editor/
# Last, so that new numbers leave the layers above as they are.
ARG OPENECRAFT_STARS=0
ARG OPENECRAFT_CONTRIBUTORS=0
ENV OPENECRAFT_STARS=${OPENECRAFT_STARS} \
    OPENECRAFT_CONTRIBUTORS=${OPENECRAFT_CONTRIBUTORS} \
    OPENECRAFT_NUMBERS_INTERVAL=3600
EXPOSE 8080
