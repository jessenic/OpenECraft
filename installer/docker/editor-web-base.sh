#!/bin/sh
# The path the web editor is also served under behind a reverse proxy that sends the
# whole address on, such as a Cloudflare Tunnel with https://example.com/editor/
# (OPENECRAFT_BASE_PATH=/editor, docs/installation.md): nginx removes it from the
# request (editor-web.conf includes the file written here) and sends /editor on to
# /editor/, where the relative addresses of the page resolve. The root keeps working.
#
#   editor-web-base.sh [<output folder>]
#
# The Docker image of the web editor runs it at every start.
set -eu
out=${1:-/tmp/openecraft}
mkdir -p "$out"
rm -f "$out/base.conf"
base=$(printf '%s' "${OPENECRAFT_BASE_PATH:-}" | sed 's:/*$::')
[ -n "$base" ] || exit 0
# Segments of letters, digits and - . _ ~ only, none of them . or ..
if ! printf '%s\n' "$base" | grep -Eqx '(/[A-Za-z0-9._~-]+)+' || printf '%s\n' "$base" | grep -Eq '/\.\.?(/|$)'; then
    echo "editor-web-base.sh: OPENECRAFT_BASE_PATH is no path such as /editor, ignored: $base" >&2
    exit 0
fi
pattern=$(printf '%s' "$base" | sed 's/\./\\./g')
cat > "$out/base.conf" <<EOF
location = $base {
    return 308 $base/\$is_args\$args;
}
location ^~ $base/ {
    rewrite ^$pattern(/.*)\$ \$1 last;
}
EOF
echo "editor-web-base.sh: the editor is also served under $base/"
