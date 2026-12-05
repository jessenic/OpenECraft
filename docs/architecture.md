# Architecture

How the crates fit together, where a new feature goes, and which rules are enforced
by tests. The analysis that led to the current structure, with the refactoring plan,
is in [architecture-analysis.md](architecture-analysis.md). The architecture the code is moving to is in
[architecture/](architecture/README.md), the plan in [roadmap/](roadmap/README.md).

## Crates and their direction

```
openecraft-i18n ──┐
openecraft-fonts ─┤
openecraft-parts ─┼─► openecraft-jt / openecraft-xt / openecraft-step / openecraft-edz / openecraft-scan
                  └─► openecraft-core ─► openecraft-api ─► editor, cli
                           │                 ▲
openecraft-client ─► openecraft-ui ──────────┘ (editor, parts-manager)
openecraft-core ─► openecraft-view (read-only project views) ─► editor, project-server
openecraft-core ─► openecraft-step (SolidCraft designs), openecraft-edz (ZIP packages)
openecraft-ui ─► openecraft-shell (commands, ribbon, panes, keys, gestures, colours) ─┐
openecraft-api ─► openecraft-session (project, undo, analysis) ─────────────────────────┼─► editor, website
openecraft-shell, openecraft-core, openecraft-ui ─► openecraft-canvas (page editor, panel views) ─┘
openecraft-auth (parts) ─► parts-server (parts, i18n), project-server (core, parts)
openecraft-web (parts, i18n; the servers' web pages) ─► parts-server, project-server
openecraft-api, openecraft-i18n ─► openecraft-site (the pages the build of the website writes) ─► website (its build and tests)
openecraft-api ─► openecraft-assistant (AI providers, agent loop, tools for agents, MCP) ─► editor, cli
```

- Library crates live under `crates/`; executables are `openecraft/` (editor),
  `cli/`, `parts-server/`, `project-server/`, `parts-manager/` and `website/`.
- A crate depends only on crates to its left. No library depends on an executable.
  `openecraft-api` has no UI dependency and no `cfg(target_arch)` branch.
- Platform code (`wasm32` versus native) exists only in `crates/openecraft-ui/src/io.rs`
  and the `main.rs` files.
- Protocol types sit beside the logic that both sides share: parts server API in
  `openecraft_parts::api` / `portal`, project server API and merge rules in
  `openecraft_core::collab`, roles, grants and their evaluation for both servers in
  `openecraft_parts::access` (the servers check, the clients offer what is allowed).
- `openecraft-auth` is native only and used by the servers alone: password hashes,
  session tokens, sign-in with directories (Active Directory, LDAP), the access
  settings file and reading the configuration files of the servers (`--config`,
  `server_config`). See [access-control.md](access-control.md).
- `openecraft-shell`, `openecraft-session` and `openecraft-canvas` are the parts of the
  editor that another application can run: the tables of the shell, the document
  state and the drawing views (see [The editor](#the-editor)). The website
  ([website.md](website.md)) builds its live demos from them, with the plugins of
  `openecraft-api` for checks, reports, commands and exports; the editor binary adds
  the windows, files, servers and settings around them.
- `openecraft-assistant` is the AI assistant without UI and without input / output of
  its own: the wire formats of the AI services, the loop of a request with its
  approvals, the tools a host offers agents (`Host`: the editor's open project, the
  command line's project file) and the MCP protocol both serve. The editor sends its
  requests and keeps keys and chats; the command line serves MCP on stdin / stdout.
  The agent program of a subscription (Claude Code, Codex, Gemini CLI) runs a request
  itself (`program`): the editor starts it with an MCP endpoint of its own and reads
  its JSON lines into the chat.
- `openecraft-site` writes the pages of the website that come from the library crates
  and the repository instead of from a hand: the symbol library, the example
  projects, the documentation, the release notes and the content files of
  `website/content`. No UI and no browser code; a hook of the website's `Trunk.toml`
  runs it (`docs/website.md`).
- `openecraft-view` holds the read-only views of a project that the editor and the
  project server's web page both show: the pages grouped by structure, the devices
  grouped by structure with their places, the icons of the page kinds and the
  serializable `ProjectView` the web page reads. The editor's navigator draws them with
  egui; nothing in it depends on a window.
- `openecraft-web` holds what the web pages of the two servers share: `common.js`
  (texts, requests, language, sign-in, the rights of the session), `access.js` (the
  administration of roles, grants, directories and the grants on one scope),
  `web.css`, the logo, the page policy (`PAGE_CSP`) and `WebTexts` (the translations a
  page loads from `/api/v1/texts`). The servers add their own pages and scripts; the
  handlers of the directories live in `openecraft_auth::admin`.
- Autodesk Vault is a server of another vendor: its requests, answer types and the
  operations of several requests (`Job`: uploads with checkout and check-in, the item
  lookup) live in `openecraft_client::vault`. The editor (`openecraft/src/vault.rs`) runs
  the jobs in the background, the command line (`cli/src/vault.rs`) blocking; item
  links reach the project through the PLM connector of `openecraft_core::integration`.

## Layers inside `openecraft-core`

The crate is one compilation unit, so the compiler does not stop a module from
reaching upwards. `openecraft/src/conventions/tests.rs` (`core_modules_respect_the_layer_rules`)
does: `CORE_RULES` lists every module with the modules it may refer to (`crate::…`
paths outside comments). The table pins the current graph: a new edge fails the test,
removing an edge means shortening a list. Entries that point upwards are the known
exceptions, to be removed over time.

Layers, bottom up (a module may use its own layer and the layers below):

1. Foundations without dependencies: `geom`, `xml`, `zip`, `sexpr` (S-expressions of KiCad's files), `xlsx` (Excel workbooks), `qr`
   (QR codes), `units` (physical units: conversion, parsing, formatting), `raster` (grey images, PNG, morphology), `wallscan` (walls, doors,
   windows and rooms found in a floor plan on paper; uses `raster`),
   `ttf` (TrueType reader and
   subsetter for PDF fonts), `params` (typed parameters and
   `Text`), `table` (report tables), `parallel` (work spread over the threads), `formula`
   (the formulas of project templates: numbers, texts, names, operators, functions such
   as `step`), `issue` (`Issue`, `Severity`; a built-in check's
   message is an English template with its arguments, `issue!(severity, target, "…",
   args)`, translated by `Issue::message()` where it is shown, so that the analysis
   survives a language change and MCP clients get a stable `key`; plugin and generated
   texts are `Issue::plain`), `keywords` (abbreviations and synonyms of device names
   for searches: "RCD" finds the residual current device).
2. `symbols`, `symlib`: symbol definitions. The 2D PXF decoder lives in
   `symlib::ema`. The macro module uses its device definitions to construct
   native multi-device window macros. Macro resolution also visits primitive text
   and literal attribute-block rows in these lower-layer definitions. The built-in library is static
   (`symbols::builtin`); the user symbols of a project are resolved through
   `Project::symbol` / `Project::symbol_table()` (`symlib::Symbols`, a snapshot the
   editing functions take as a parameter), never through process-wide state.
3. `model` with its data submodules (`model/panel.rs`, `model/forms.rs`, …): the
   project file format. Data only, serde, no evaluation. The feature modules re-export
   their data types from here and keep the logic.
4. Evaluation of the model that everything else builds on: `index`, `references` (live function and discipline links), `netlist` (with
   `netlist::junctions`, the target tracing of directed T-junctions),
   `structure` (with the page aspects of a page designation such as the document
   kind), `sections` (page sections: tree, numbers in the page names), `page_tree`
   (the pages grouped by the levels of their designation, sorting by designation), `frame`, `wirenum`, `history`, `translation`, `options`,
   `potentials`, `functions`, `properties`, `props`, `numbering` (device and page
   renumbering), `text` (free texts: lines,
   wrapping, rotation, path function texts).
5. Feature logic and page editing: `ops`, `letter_codes` (the letters of device tags after IEC 81346-2: object classes of devices from their own class, symbol or part, schemes with classes of their own, the letters of new devices, conversion), `routing` (schematic wires: routes, wires that follow a move), `arrange` (align, distribute, multiple copy), `device_boxes` (freely drawn device boxes and their device connection points; `ops` uses it for new points), `grips` (the grips of a selected shape, image, dimension, structure or device box: what dragging one changes; turning shapes, images and texts; `grips::symbol`: the same for the elements of a symbol in the symbol editor), `panel`, `electrical`, `installation` (outlets, switches and lights in the rooms and the final circuits feeding them: cable lengths, voltage drops, spare protective devices), `fluid`, `plc`,
   `plc_hw`, `field`, `routing3d`, `strips`, `plugs`, `pinout` (connector faces, flat cables), `harness`, `marking`, `forms`,
   `inspection` (the inspection and test report: its data, visual inspection and
   signature, the circuits with their limits and results, the verdicts; shared projects
   merge the header and the results of each circuit as records, like the review),
   `report_blocks`, `revision`, `review`, `compare`, `simulation` (the circuits of the
   project simulated: `Circuit` with the nets as nodes and the paths through the symbols
   as branches, `Run` with the states of the devices, the time, and the voltages and
   currents of the present switching state; `simulation::models` are the device models
   that tell what a symbol is, the built-in ones of `simulation::devices` and those of
   plugins, `simulation::ratings` reads the data of the devices, `simulation::scenario`
   plays the scenarios stored in the project (`model::simulation`: steps that operate
   devices, let time pass and say what is expected), `simulation::reports` makes the
   tables and the issues of the project check of them and `simulation::live` is what a
   page shows of a run: the colours of its wires and symbols, the conducting paths and
   the currents of its wires (`simulation::flow`), drawn through `render::Draw`;
   `simulation::probe` is what an instrument reads at a wire or a symbol,
   `simulation::trace` records states and values over the time and draws the timing
   diagram, `simulation::snapshot` makes pages in the simulated state and the timing
   diagram as SVG and PDF; `simulation::st` reads and runs Structured Text and
   `simulation::plc` is the PLC of a run: its inputs and outputs as points of the
   circuit, the cycles of its program and the values set by hand; `simulation::trip`
   is how the protective devices of a run trip by their characteristics of
   `protection`; `simulation::motion` is what the circuit moves: the cylinders of
   the fluid plan (`electrofluid`) and the motions of the project with the position
   switches they actuate; `simulation::leads` are the cores of the cables with a
   length, whose resistance parts a net into the nodes they join, and
   `simulation::pressure` are the pressures and flows of the fluid power plans
   (`fluid`): the hose lines as nodes with the valves, fittings and cylinders between
   them, solved like the circuit (`simulation::solve`)), …
6. Derived data and the registry: `analysis` (`Analysis`: index, netlists,
   connections, wire ends, panel wiring, routing, field plan, report tables on demand), `checks`
   (the built-in checks as `Check` entries), `reports` (the built-in tables as `Report`
   entries), `exporters` (the built-in exports as `Exporter` entries), `importers` (the
   built-in importers of project files of other programs as `Importer` entries), `ext`
   (the registry kinds), `cross_select` (what a selection on a page is in the panel layout
   and back: cross-select mode, Show in schematic).
7. Output and exchange formats: `render`, `svg`, `pdf`, `dxf`, `dxf_import`, `dwg`,
   `export3d`, `solidcraft` (designs of the CAD SolidCraft: read, the meshes of `export3d`
   written), `aml`, `integration`, `kbl` (harness data as KBL / VDA 4964),
   `harness_export` (harness interface: JSON, wire processing list, 3D bundle), `wire_machines`
   (the processing list as Komax, Schleuniger and Rittal Wire Terminal files), `kicad`
   (netlists, boards as devices and symbol libraries of KiCad), `freecad` (the panel
   layout as a FreeCAD macro, device positions from a FreeCAD document), `epr` (projects
   of Elektroplanung read as a project: the container, its records, the drawing of a
   symbol for a placed symbol, the conversion, the rooms and doors in the drawing of a
   floor plan and their building in the layout; `docs/epr-format.md`).
8. Project files, sharing, verification: `archive`, `storage` (the project as a set of
   files: the split format for version control), `share` (share links: the project in
   the address of the web editor), `collab`, `projects`, `verify`, `sample`,
   `project_templates` (bundled and user templates, their parameters, formulas and page
   conditions, the templates folder; the bundled motor starters are drawn with the
   page builder of `sample`).

Known upward edges (listed in `CORE_RULES`, to be removed): `structure`, `macros`,
`page_templates` and `document` use `ops` (`macros` also `device_boxes`, for the points
of a saved device box); `field`, `document` and `review` draw with
`render` (and `field` with `svg`); `production` writes DXF; `panel` uses `analysis`
(routed wiring), `plc_hw` uses `ops`; `model` and `symlib` refer to each other
(`Project` carries the `symlib::SymbolCache` of its user symbols). `analysis` and `ext`
refer to each other (the registry kinds take an `&Analysis`).

## The editor

- `crates/openecraft-session/src/session.rs` holds the document state: the open project, its undo
  history, the analysis (rebuilt after committed changes and language changes, with the
  reports and checks of the registry), the device index, the saved revision and the
  file name. It has no UI code and is unit tested; `App` adds the windows. The
  analysis is incremental: `analysis::Cache` keeps the netlist scan of every page
  (`netlist::Scans`, keyed by page id and a fingerprint of its wires and symbols), so
  a change scans only the changed pages again; the checks run on several threads where
  the platform has them (`analysis::par_map`, sequential in the browser).
- `crates/openecraft-session/src/simulator.rs` holds the running simulation of the open
  project (`Simulator`): built from the analysis with the device models of the plugins,
  advanced with the clock, operated by clicks (a push button is released by itself) and
  started anew when the project changes; it records the states of the devices and the
  values at the probes (`Simulator::diagram`). It is not part of the project and not
  saved. `openecraft/src/app/simulation_ui.rs` adds the Simulation workspace: the page
  shows `Simulator::live` through `Editor::live` and cannot be edited meanwhile, the
  pointer reads `Simulator::reading`, the pane *Timing diagram* draws the recorded
  values and the pane *PLC program* edits the program of the project
  (`Project::simulation`, written by the command `set_plc_program`) and lists
  `Simulator::watch`.
- `openecraft/src/autosave.rs` keeps the autosaved project and parts database in the
  app's `openecraft_ui::io::Store` (a file per key on the desktop, IndexedDB in the
  browser) and decides when a value read back at start-up may replace the start-up
  one; once the store works, it packs and writes on another thread.
- `crates/openecraft-canvas/src/simulation.rs` is what the page editor shows of a running
  simulation (the live page, the reading under the pointer); the simulation itself is
  `openecraft_session::simulator`, so the editor and the website run the same one.
- `crates/openecraft-canvas/src/jobs.rs` runs work that would hold up the window on another thread
  (exports with an analysis of their own from `Session::snapshot`, reading model and
  parts files); `App` applies the results when they are there. After an edit that
  changes routes the session searches the 3D routing on another thread as well
  (`Analysis::build_kept`, `routes_pending`). Without threads (the browser) the work
  is done at once.
- `openecraft/src/updater.rs` updates the installed editor from the GitHub releases on a
  thread of its own (`openecraft_client::update`: the latest release, versions, the file
  of an installation, the check against `SHA256SUMS`); `App` only shows its state
  (`app/update_ui.rs`). Nothing in the window waits for the network.
- The shell (see `docs/ux-workplan.md`) is described by four modules without UI code,
  each unit tested: `crates/openecraft-shell/src/commands.rs` is the table of every command of the
  editor (id, title, tooltip, icon, kind, default keys, the pane it shows);
  `crates/openecraft-shell/src/ribbon.rs` places the commands in the tabs and groups of the ribbon,
  the backstage pages and the quick access row, assigns key tips and holds the user's
  customisation; `crates/openecraft-shell/src/dock.rs` lists the panes (page, navigators, Insert
  center, properties, panel layout and wiring panes, and every tool as a `ToolPane`)
  with the default arrangement of each workspace (`egui_tiles`, one tree per
  workspace); `crates/openecraft-shell/src/workspaces.rs` the built-in and saved workspaces.
  `openecraft/src/insert_center.rs` holds the search, favorites and recently used
  entries of the Insert center, `crates/openecraft-shell/src/shortcuts.rs` the keys of every command,
  `crates/openecraft-shell/src/gestures.rs` the mouse gestures and modifier keys of the views,
  `crates/openecraft-shell/src/style.rs` the state colours (light and dark, tested for contrast).
  The tests check that every command has a place in the shell and every pane a
  command, so a new feature cannot be unreachable. Icons are vector paths in
  `openecraft_ui::icons`.
- `openecraft/src/app.rs` is the composition root: the `App` struct, start-up, the frame
  loop and the handful of helpers every pane needs (`notify`, `goto`, `show_pane`,
  `set_workspace`, `replace_project`, `add_page`). The ribbon and quick access row
  (`app/ribbon_ui.rs`), the backstage (`app/backstage.rs`), the status bar, the command
  search, the settings dialog, the start page, the help pane, the Insert center and
  the running of commands (`app/commands_ui.rs`) are `impl App` blocks in modules of
  their own; `app/dock_ui.rs` draws the panes, the page tabs and the panes floating
  as windows (tools open floating unless the user docked them: `dock::Placement`);
  `app/pane_windows_ui.rs` draws the windows of their own with panes, for another
  monitor, as egui viewports (`openecraft_shell::pane_windows`: a tile tree per window,
  each pane in one place, the page in the main window); `app/window_frame_ui.rs` makes
  the quick access row the title bar of the main window, which has no frame of the
  system on Windows and Linux. Each tool is a pane function (`fn …_pane(&mut self, ui)`) in its module
  under `app/` with a state struct; its `open` flag asks for the pane to be shown.
  Small one-shot dialogs (rename, move by, save as macro, part selection, export
  parameters) stay windows (`app/windows.rs`).
- Rules that change the project (page order, deleting pages, renaming devices) live
  in `openecraft_core::ops`, so the command line and the MCP server share them.
- The editor names core modules as `openecraft_core::…`; `main.rs` re-exports
  nothing (checked by `conventions/tests.rs`).

## Where a new feature goes

1. Data that is stored in the project: a type in the model layer, a field of
   `Project` (with `#[serde(skip_serializing_if)]` for empty values), a conversion
   step in `archive::convert` if an existing field changes meaning.
2. Logic: a module in the feature layer with its tests in `<module>/tests.rs`.
3. Checks, reports, exports, commands: registry entries (`openecraft_api::Registry`,
   see `docs/plugins.md`), so that the editor, the command line and the MCP server
   offer them at once. A built-in check goes into `openecraft_core::checks::builtin`,
   a built-in report into `reports::builtin` (one `ReportKind` with a name and title
   key), a built-in export into `exporters::builtin`; the built-in plugins of
   `openecraft-api` publish these lists. A command on the project is an entry of the
   `COMMANDS` table of its area in `crates/openecraft-api/src/builtin/<area>.rs`
   (`fn(&mut Project, &Args) -> Result<Value, String>`, tested through the
   `builtin::testing` session). Only tools that need the session or the machine
   (project files, undo, exports to files, the parts server) stay `Tool`s in
   `cli/src/tools/`. Front ends never special-case one of them: they enumerate
   `Plugins`.
4. UI: a module under `openecraft/src/app/` that draws and sends actions; rules that
   change the project go to core (`ops` or the feature module) so the command line can
   use them. A new tool is a pane: a `ToolPane` variant, a command in
   `crates/openecraft-shell/src/commands.rs` that shows it and a place in a group of
   `crates/openecraft-shell/src/ribbon.rs` (the tests fail otherwise).
5. Texts: English in the code, through `tr` / `tr_fmt!` / `tr_const!`, with catalog
   entries in the four required languages and, where possible, the further ones (see
   AGENTS.md).

## Decisions

- **Formatting (2026-10-24).** The sources are not in rustfmt's shape: `cargo fmt
  --check` with `max_width = 160` reports 2 884 differing hunks (5 188 at the default
  width). A one-time reformat would conflict with every branch in flight, so there is no
  `rustfmt.toml` and `cargo fmt` is not run. Match the surrounding code by hand. Revisit
  when the branches are quiet; the reformat is then one commit of its own.
- **Long functions.** `clippy.toml` sets `too-many-lines-threshold = 150` and the editor
  and core enable `clippy::too_many_lines` outside tests. Existing offenders carry an
  explicit `#[allow(clippy::too_many_lines)]`; remove the allow when you split one.
- **Undo** is snapshot based today (`history.rs`): the history commits by comparison. It is
  being replaced by typed operations ([ADR 0002](adr/0002-operations-write-path.md), roadmap
  item 2.3); new code writes through operations or `Ctx::edit`. Heavy payloads (part models, embedded documents) are shared
  with `Arc` so that comparison and cloning stay cheap.
- **No crate split (2026-10-24).** After the layering, `cargo check -p openecraft-core`
  from a clean build of the crate takes 16 s on the development machine, and the
  longest module files are `model.rs` (1 260 lines) and `reports.rs` (1 005 lines).
  That does not justify splitting the crate; the layer table gives the boundaries a
  split would follow if build time ever demands it (`model` + foundations, `analysis`
  with checks and reports, the output formats with `acadrust` and `jt` behind
  features).
- **Report names.** Since file format 2 pages, report blocks and forms name reports
  by their snake_case name (`ReportId`), so reports of plugins can be report pages.
  `ReportKind` stays the enum of the built-in kinds; files of format 1 are converted
  when opened.

Page property evaluation uses `sections` for local sheet numbers and section counts.
Symbol property blocks take their page/project context from the rendering caller;
part fields keep the selected function assignment. Page template property defaults
remain data in `model/page_templates.rs`, applied by the shared template insertion.
