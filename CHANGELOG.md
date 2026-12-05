# Changelog

The notable changes of each OpenECraft release. The section of a version is the text of
its GitHub release ([docs/releasing.md](docs/releasing.md)).

## [0.1.6] - unreleased

- **Wire processing machine formats:** the wire processing list of a harness is also
  exported for Komax (`wire_komax`, CSV), Schleuniger (`wire_schleuniger`, XML) and
  Rittal Wire Terminal (`wire_rittal`, CSV): one wire per row in processing order with
  cut length, colour, cross-section, stripping lengths, terminals and seals; every row
  names its harness and both ends, so wires that share a number stay apart. The vendors
  publish no complete file specifications, so the column names are the commonly
  documented shape and may need mapping in the machine's import profile.
- **Faster import of EPLAN catalogs whose parts share macros**: `parts_import` reads and
  decodes a macro shared by a family of parts once for all of them, and the files of
  the parts no longer make it send the parts a few at a time. Each folder of a catalog
  is listed once when looking for the macros and pictures of its parts, which makes an
  import from a network share or a mounted folder several times faster.
- **Faster 3D view of large layouts:** both the processor and the graphics card draw
  only the equipment in view, and a click searches only it for what it picks; zoomed out
  on 10,000 boxes the processor drawing takes about 11 ms instead of 420 ms. Nothing
  looks different.
- **PLCnext export:** *File › Export* writes the PLC points as global variables of a
  PLCopen XML file (IEC 61131-10) with their `%IX` / `%QX` addresses, which Phoenix
  Contact PLCnext Engineer imports (exporter `plc_plcnext`); analog points have their
  data type, an elementary one of PLCopen or else a derived type of that name.
- **Object snaps and a spatial index per page:** *Edit > Object snap* snaps the pointer to
  endpoints, midpoints, intersections, perpendicular feet, tangent points and centres of
  wires, lines, polylines, circles, arcs and the connection points of symbols, with a marker
  and the name of the snap at the pointer (perpendicular and tangent start from the last
  point of the wire or graphic being drawn); a symbol being placed or a part dragged in
  keeps the snap of its connection points and the grid. Selecting and snapping look only
  at the items near the pointer through an R-tree of the page, so both stay under 1 ms on
  a page of 50,000 objects.
- **Command line (roadmap 1.17):** the status bar has a command line (Ctrl+Shift+K or
  Home › Find › Command line). Type the name of any command of the editor or of a plugin
  (`save_as`, `zoom in`, `align_items`) or a short alias (`l` line, `rec` rectangle, `c` circle, `m` move, `sa`
  save, `u` undo, and more) or a word of its title in your language, and press Enter;
  the best match is shown while you type, Esc clears. Typed points of the status bar
  also take a length and an angle: `@50<30` is 50 mm from the last point at 30 degrees,
  counter-clockwise from the right. Window selection (drag from left to right: items
  inside) and crossing selection (from right to left: items touched) were already in the
  page editor and are covered by more tests. Still open: dynamic input at the cursor.
- **Arrow keys in the ribbon:** with the key tips on (Alt or F10), the left and right
  arrow keys move through every ribbon tab, wrapping around at the ends.
- **Add pane in the pane menu:** the three-dot menu of a pane lists the closed panes
  (tools, navigators, Insert center, properties, layout panes), by area as in
  *View › Panes*, and adds the one picked as a tab beside the pane.
- **The parts server's dashboard no longer runs out of memory:** opening the web page
  read every part with its 2D and 3D models into memory to draw the dashboard, which a
  database with large models could not afford; the server was stopped by the system
  and the page answered with an error. The dashboard now counts the parts one at a
  time.

## [0.1.5] - 2026-12-04

- **Circuit simulation** (#263): the circuits of a project are simulated. Push buttons,
  switches and protective devices are operated, relays pick up and drop out after their
  times, on- and off-delay contacts follow, lamps light, motors run, power supplies and
  transformers feed their circuits; every potential has its voltage and every device its
  current and power (direct, single- and three-phase circuits). Values the project has no
  data for are assumed and listed (report *Simulation: assumed values*). A project keeps
  **scenarios**: steps that operate devices, let time pass and say what is expected
  (`press -S1; wait 0.2; release -S1; expect -K1 on; expect -P1 current > 0.05`); the
  check *Simulation scenarios* plays them and reports what they did not expect, the
  reports *Simulation: voltages and currents* and *Simulation: scenarios* list the
  results. Command line and MCP: `simulate`, `list_simulation_devices`,
  `set_simulation_scenario`, `list_simulation_scenarios`, `delete_simulation_scenario`
  and, step by step, `simulation_step`, `get_simulation_state`, `stop_simulation`.
  Plugins add **device models** that tell the simulation what a symbol is in the circuit
  (`Registry::device_model`, `device_models` of external plugins). The editor has a
  **Simulation workspace** (Tools › Simulation, F5 runs and ends it): the page shows the
  running simulation, live wires red, the return path blue, dead wires grey, working
  loads orange and actuated contacts green with the paths they close. A click on a push
  button presses it for a moment (Shift+click keeps it pressed), a click on a switch, a
  protective device or a sensor changes it over. The time can be paused, stepped by
  10 ms, reset and slowed down to 1/100; the pane *Simulation control* lists the devices
  with their state, voltage and current and the scenarios of the project, which are
  written, played and checked there. While the simulation runs the pages cannot be
  edited; a changed project starts at rest again. The pointer over a wire or a symbol
  reads **voltage, current and power** there, beads run along the wires in the
  direction of the current, and the pane *Timing diagram* shows the states of the
  devices over the time; Alt+click on a wire or a symbol adds its voltage or current as
  a probe. Export saves the page or all pages in the simulated state (SVG, PDF), the
  timing diagram (SVG) and the recorded values (CSV); the same are the exports
  `simulation_svg`, `simulation_pdf`, `simulation_timing` and `simulation_traces` of
  the command line, after a scenario or steps. The **PLC runs a program in Structured
  Text** (IEC 61131-3: assignments, IF, CASE, FOR, WHILE, REPEAT, the timers TON, TOF
  and TP, the counters CTU and CTD, the edges R_TRIG and F_TRIG, SR and RS) cycle by
  cycle: its inputs read the voltages of the circuit, its outputs feed it. The pane
  *PLC program* holds the program and its cycle time and lists the inputs, outputs and
  variables to watch and to set by hand; a click on an input or output on the page
  sets it too. Scenarios set and expect variables of the PLC (`set Reset on`,
  `expect Count = 3`), the project check reports a program that cannot be read, and
  the commands `get_plc_program` and `set_plc_program` read and write it from the
  command line and for AI agents. **Protective devices trip**: a circuit breaker, a
  fuse or a motor protection switch with a part carries an overload for the time of
  its characteristic and opens a short circuit at once; the short-circuit current of
  the supply point limits what the mains deliver. **Faults** are put into a device
  with the right mouse button in the pane *Simulation control* or by the steps of a
  scenario (`fault -M1 short`, `fault -K1 open`, `fault -P1 earth`, `repair -M1`): a
  short circuit, an interruption or an earth fault. **Diodes and LEDs** conduct in one
  direction only, and a motor that runs shows whether it turns forward or in reverse
  (`expect -M1 forward`). **Motions**: what the circuit moves takes its time and
  actuates its position switches. A cylinder of the fluid plan extends while the coil
  of its valve is on and goes back by its spring or by the second coil; the position
  switches linked to it are actuated at the ends of its way. A project adds motions of
  its own (a slide, a part on a conveyor, a level: pane *Simulation control* ›
  *Motions*, commands `set_simulation_motion`, `list_simulation_motions`,
  `delete_simulation_motion`) with the devices that move them, the time for the way
  and the part of the way each position switch is actuated on. The pane shows where a
  motion is and puts it there by hand, the timing diagram draws its way, and scenarios
  put and expect it (`set -MM1 100`, `expect -MM1 on`, `expect Slide > 50`). A position
  switch put by hand stays until its motion passes it.
  **Cables lose voltage**: a core of a cable with a length and a cross-section has the
  resistance of its conductor, what it feeds gets less voltage and a relay behind too
  long a cable does not pick up; the pointer reads the loss in volts and percent, and
  the report *Simulation: voltage drop of the cables* lists it. **Motors start**: a
  motor takes its starting current (property *Starting current ratio* or `Locked rotor
  current` of its part, otherwise 5 times the rated one) until it has come to its speed
  in its *Run-up time*, and a motor that is **blocked** (`fault -M1 blocked`) keeps it
  until its protective device trips. **Contacts bounce** with the option *Contacts
  bounce when they close* (pane *Simulation control*, command `set_simulation_options`):
  a contact that closes opens and closes twice more within the *Bounce time* of its
  device. **Pressures and flows**: the fluid power plans are calculated with the
  circuit. Sources, pumps and compressors feed their lines, 3/2, 4/2 and 5/2 valves
  follow their coils, non-return valves, flow control valves and pressure regulators do
  their work, and a cylinder moves by the pressures on its piston as fast as its valves
  and hoses let it (properties *Piston diameter*, *Piston rod diameter*, *Stroke*, *Flow
  rate*, *Operating pressure*). Hoses under pressure are red and vented ones blue, the
  pointer reads pressure, flow and the speed of a piston, Alt+click records the pressure
  of a hose, and the report *Simulation: pressures and flows* lists them. The symbol of
  the 5/2 directional valve shows its positions by its port numbers (1 to 2 at rest).
  The **demo project** (example
  *4 · Conveyor with PLC and control cabinet*) has a PLC program, a part that travels
  on the conveyor past the proximity switch and four scenarios; the **website** runs
  the simulation live (*Simulate* in the schematic demo: click the push buttons on the
  page, read voltages and currents under the pointer, play the scenarios). The
  documentation has a chapter [Circuit simulation](docs/features/simulation.md), and
  the texts of the simulation are translated into all 20 languages.
- **AI subscriptions in the assistant**: the AI assistant of the desktop editor also
  works with a Claude, ChatGPT or Gemini subscription instead of an API key. *Settings ›
  AI assistant › Add an AI service* offers *Claude subscription (Claude Code)*,
  *ChatGPT subscription (Codex)* and *Gemini subscription (Gemini CLI)*: the editor runs
  the agent program installed and signed in on this computer for each request, so it
  never sees the account. The program reaches the open project only through the tools of
  the editor (an MCP endpoint of its own), its changes wait for approval like those of
  the assistant, each request stays one undo step, and a chat goes on with the session
  of the program.
- **Split projects in the web editor**: opening the index file (`.oecp`) of a split
  project asks for its folder, and the browser reads the files of the project from it
  (other files and hidden folders such as `.git` are not read); a browser that cannot
  hand over folders says so as before.
- **Saving back in the web editor**: in Chromium browsers (Chrome, Edge) *Save* writes a
  project opened in the browser back where it came from: a project file (`.oec`), an
  archive (`.oecz`, written anew) or the folder of a split project, where only the
  changed files are written and those of deleted pages and records removed. The
  browser asks for the right to write at the first save. A save into a folder is
  refused when another program (git) changed a file it would write or remove since
  the project was opened, and a folder with a stopped save of the desktop program is
  not opened. After *Save as*, *Save* no longer writes to the file opened before.
  Other browsers download a project file.
- **Macros of EPLAN catalogs in folders below**: a parts XML file that lists the
  parts of several folders (such as a vendor's catalog of a product family next to the
  folders of its products) finds the macros and pictures it names in those folders by
  their path. Before, only the files next to it were found and the parts got the error
  "Missing EMA" instead of their macro. Only files below the folder of the XML file
  are taken, and macros of the same name in different folders stay apart.
- **Large EPLAN catalogs import with little memory** (#408): `parts_import` of an EPLAN
  parts XML file reads the macros, pictures and 3D models of a few parts at a time,
  merges them and uploads them before it reads the next ones, in requests of at most
  8 MB (also from the parts manager). A catalog of 132 parts with 139 macros took 2 GB
  of memory and now takes about 140 MB, the parts server about 120 MB instead of
  460 MB; the parts, files and renames on the server are the same. The parts server
  needs less time for an import:
  it reads only the file lists of a part and its history to see which files are left,
  searches the database for unused files only when a change drops a file, and reads
  and writes the models of a part at once (the same import now takes 15 s of its
  processor time instead of 31 s, importing it again 24 s instead of 119 s).
- **Faster start of the parts server**: on start the server deletes files no part
  refers to. On SQLite it now finds the files still in use in one pass over the parts
  and their history instead of one pass per file, so a server with thousands of
  attachments (macros of a vendor package) starts in seconds instead of not coming up
  for many minutes.
  Imports get faster for the same reason: a change of many parts with attachments
  makes one pass instead of one per file.
- **3D macros of current EPLAN versions** (#398): the meshes of EPLAN 3D macros with
  normals, as most macros saved by EPLAN 2026 and 2027 have, are read. Their parts got
  no 3D model before, and the import said their bodies had no mesh this version reads.
- **History retention of the parts server**: how much history each part keeps is a
  setting now, `--history-keep` (default 20, as before) and `--history-max-age-days`
  (no limit by default), also as `OPENECRAFT_HISTORY_KEEP` /
  `OPENECRAFT_HISTORY_MAX_AGE_DAYS` and `history_keep` / `history_max_age_days` in the
  configuration file. The newest entry of a part always stays; lowering the limits trims
  the history at the next start. Administrators trim it and compact the database at
  once with *Compact database* on the web page (*Export and backup*) or in the parts
  manager (*Users*), the command line tool
  `parts_compact` (optionally with lower limits) or `POST /api/v1/compact`; files only
  the removed versions used are deleted, and SQLite makes the compacted copy while the
  server goes on serving, so that large EPLAN imports no longer leave gigabytes of old
  versions behind.
- **Compressed parts database**: the SQLite storage of the parts server keeps the part
  data, models and macros, the history and the files (EPLAN macros, XML, text; images
  and archives as they are) compressed with zstd. Databases of earlier versions are read
  as they are; *Compact database* compresses their rows. **This is one way:** a server of
  an earlier version cannot read a database (or a `GET /backup` file) this version wrote,
  and would hand out compressed bytes as files, so take a backup before updating if you
  may need to go back to an earlier version.
- **SolidCraft designs** (#387): the native files of the parametric CAD SolidCraft
  (`.sc`) are read and written wherever 3D files are. A part takes a design as its 3D
  model (part editor, parts manager, Autodesk Vault): the bodies of the model SolidCraft
  keeps with the design, placed by its components, B-rep faces tessellated from their
  exact NURBS form, mesh bodies as they are. The panel layout and the harnesses are
  exported as designs (*Panel layout in 3D (SolidCraft)*, *Harnesses in 3D
  (SolidCraft)*; exports `solidcraft` and `harness_solidcraft`): a component per
  enclosure or harness with a coloured mesh body per item, z up. The data portal files
  `.sc` files as 3D models.
- **Readable T-junctions**: the wire to the second target of a directed T-junction now
  bends into the junction's diagonal instead of starting at its point, so the branch
  leaves the through wire at an angle and no longer looks like a small triangle. The
  diagonal takes the wire's colour (wire colours by potential, two-colour wires) and
  its selection; a wire between two T-junctions on neighbouring grid points bends at
  both ends. The variants in the Properties pane and the T-junction tool show the same.
  Crossings and bridges are drawn as before.
- **Contact images that can be placed** (#386): the contact image of a thermal overload
  relay no longer lies on the conductor of its third pole: coils and overload relays draw
  it right of all their connection points. Dragging the contact image of a selected
  symbol places it by hand, *Reset* in *Property placement* puts it back.
  *Connections › Cross references…* draws contact images below the symbol or at the
  bottom of the page (a symbol can have its own place), and *Also for other devices with
  auxiliary contacts* gives motor protection switches, circuit breakers and the other
  main functions a contact image of their contacts too. Commands `place_contact_image`,
  `set_cross_references --contact_image_place --contact_image_devices`.
- **Order data in the device list** (#363): the device list and the panel legend show
  the manufacturer, type number and order number of a device's parts (columns
  *Manufacturer*, *Type number*, *Order number*, shown when a listed part has a value;
  in report forms and drawn forms as `{Manufacturer}` …). A device with several parts
  has one row per part, its own values in the first row and its tag in every row; the
  form option *Leave repeated values of the first column blank* shows the tag once.
- **Structure overview, cable totals and duct and rail totals** (#354): three new
  reports. *Structure overview* lists every structure identifier and page aspect code
  (`=POWER`, `+CAB1`, `&EFS` …) with its description and the number of pages and
  devices that use it, in the order of the page tree: the legend at the front of the
  documentation. *Cable totals per type* sums the cable lengths per part, or per type,
  cores and cross-section, for ordering from drums. *Duct and rail totals (stock bars)*
  sums the cut lengths of the wiring ducts and mounting rails per part and gives the
  bars to order: of the part's `Stock length`, of the length of a part sold by the piece
  or of the panel rule *Stock length*; the panel rule *Busbar systems in the duct and
  rail totals* (`panel_rules --busbars_in_totals`) lists the busbar systems in it too.
  The check of profiles longer than the stock takes
  the length of a part sold by the piece too. Report names `structure_overview`,
  `cable_totals`, `ducts_rails_totals`.
- **Copied PLC symbols stay analog** (#388): a copy of the PLC analog input or output
  made in the symbol editor kept its drawing but became a PLC digital input, with bit
  addresses (`I0.0`) instead of words (`IW64`). A PLC connection point now carries its
  signal type (digital or analog input or output), which a copy keeps and the symbol
  editor sets for a symbol of the function *PLC connection point*. Copies made before
  get theirs back there.
- **Parts server behind Cloudflare Access**: with `cloudflare_access` in the access
  settings the parts server signs users in with the token of a Cloudflare Access
  application (Entra ID or another identity provider): it checks the signature with
  the team's keys, creates the account of the user at the first request and takes its
  groups from the token; the users list shows when Access last signed each one in.
  `--trusted-proxy` (`trusted_proxies`) counts failed sign-ins
  for the client a reverse proxy such as cloudflared names. See
  [docs/access-control.md](docs/access-control.md). The project server takes the same
  setting and `--trusted-proxy`: its web page and a web editor on the same host sign in
  through Access, and the desktop editor signs in with *Sign in with Cloudflare Access*
  in the project server settings; a user the server knows needs no user name for
  locks. The servers fetch the keys of Access at the start, refuse changes that
  pages of other sites send with the cookie of Access (behind a trusted proxy that
  rewrites `Host`, its `X-Forwarded-Host` names the host asked for), and keep email
  addresses for the users of Access when users register themselves.
- **Remembered parts-server sign-ins**: the editor and the parts manager save the sign-in
  of a parts server in Windows Credential Manager (*Remember sign-in*, removed by
  *Sign out*); the command line and the MCP server use it when no token is given.
- **Sign-in with Cloudflare Access** (managed OAuth): the editor and the parts manager
  show *Sign in with Cloudflare Access* when Access in front of the parts server asks for
  a sign-in (in the data portal and in the server settings of the parts management,
  which also gained the user name and password of the data portal); the web browser
  opens the sign-in of the identity provider (e.g. Entra ID),
  and the sign-in is kept in Windows Credential Manager and renewed, one program at a
  time. *Cancel* ends the wait for the web browser, and the other functions stay usable
  meanwhile. The saved sign-in comes before a token typed in, as Access lets no other
  token through. The command line and MCP sign in with `parts_sign_in_access`
  (`parts_sign_out_access`) and use it for every request, also when a token of the
  server is given (`OPENECRAFT_TOKEN`); a refusal of Access says to sign in. The sign-in pages must be
  https, and a sign-in is never sent to another server when its address is edited.
- **Servers and web editor under a path**: `--base-path /parts` (`base_path`) lets the
  parts server and the project server answer under a path, for a reverse proxy that sends
  the whole address on (one Cloudflare Tunnel hostname for all of them), and still at the
  root. Their web pages and the web builds of the editor and the parts manager use
  relative addresses; the editor's Docker image takes `OPENECRAFT_BASE_PATH`.
- **Server pages behind caches**: the web pages of both servers name their scripts,
  styles and logo with the hash of their content (`common.js?v=…`), so browsers and a
  cache in front such as Cloudflare keep them for a year and never mix a new page with
  old scripts; a version that is not the one of the file served is not kept. Behind Cloudflare Access the page shows the user Access signed in
  instead of its sign-in form; *Sign out* ends the sign-in of Access.
- **Servers of a hosted web editor**: `partsServer` and `projectServer` in `config.js`
  beside the page (`OPENECRAFT_PARTS_SERVER_URL`, `OPENECRAFT_PROJECT_SERVER_URL` in the
  Docker image) are the servers the web editor and the web parts manager start with,
  e.g. `/parts` for a parts server on the same host. A server address the user never
  changed gives way to them, and the requests of the web builds send the cookies of
  their own site, so servers behind the same Cloudflare Access as the page work with
  its sign-in.
- **Part pictures in symbols** (#367): the symbol editor's tool *Part picture* draws a
  placeholder for the product picture of a part of the device, as fields are for texts:
  the picture of its main part, of the part at a position of its parts list or of the
  part assigned to the function, fitted into the placeholder keeping its aspect ratio,
  centred and upright. One symbol so shows the picture of any part on overview, network
  or bus pages; a part without a picture shows a fallback image of the symbol, or
  nothing. Drawn on the page and in PDF and SVG exports (DXF: its frame); a changed
  picture of the part shows up at once.
- **Cross references of interruption points with the device they land on** (#364):
  *Connections › Cross references…* sets the text of the cross reference of
  interruption points as a pattern with placeholders: `{ref}` (the reference as before,
  the default), `{page}`, `{column}`, `{label}`, `{device}` and `{device.short}` (the
  device the conductor reaches first from the counterpart: a terminal, plug pin or
  device connection point) and `{pin}` (its connection point, `1:a`, `3@2`), so that
  `{device.short}:{pin} {ref}` shows `-XD1:1:a /3.2`. A placeholder without value drops
  its separator; a point can have its own text in its property *Cross reference text*.
  Command `set_cross_references --interruption_text`.
- **Letter codes of the project's own** (#358): *Structure management › Letter codes ›
  Codes of the classes* lists every letter-code class with the letters of its symbols
  and its code, and the codes can be changed there (`-QA1` for a contactor, `-SJ1` for a
  push button): the scheme becomes the project's own, starting with the codes of the one
  chosen before, and a project template passes it on to the projects created from it.
  Commands `list_letter_codes` and `set_letter_code`; `renumber_devices --letter_codes`
  first gives the devices whose letters do not fit the code of their class.
- **Macros from the command line and MCP** (#360): `save_macro` saves items of a page
  or a whole page as a macro, or a further variant of one, in a macro library file with
  the project data it uses, as the editor does; `list_macros` and `delete_macro` show
  and remove the macros and variants of the file; `insert_library_macro` inserts one of
  its macros in a variant. `insert_macro` takes a library too, with the macro's name and
  variant; both place a window macro as a macro box, as the editor does, and insert a
  page macro as a new page. `make_macro` returns a macro as JSON.
- **Macros keep their strip, plug and PLC data** (#361): a copied selection or window
  macro carries the order, jumpers and levels of its terminals, the pin order of its
  plugs and the PLC cards of its points with their stations. Inserted terminals and
  pins take the next free numbers in that order, with the jumpers under new numbers and
  the spare terminals on a new strip; a jumper to a terminal outside the macro is left
  out. A plug the project has already gets a new tag, like a device, instead of growing
  past the pins of its part; PLC points on a card the project has take its next free
  addresses, and a card the project lacks is added with its station.
- **Report pages of plugins in exports** (#366): the rows of a plugin's report may say
  which page they lead to (`targets` of the answer to `report`), so a table of contents
  built by a plugin is clickable in the PDF like the built-in one. A frozen table keeps
  where its rows lead (`links`, page ids). The PDF of a project archive now has the
  report pages of the loaded plugins too; a report page whose plugin is not loaded and
  that has no frozen table says so instead of staying empty. Every request to an
  external plugin names the language the texts are generated in (`lang`).
- **Meter cabinet wizard and the rules of the grid operators** (#265): *File › New ›
  Meter cabinet wizard…* plans a meter cabinet and its distribution from a few answers
  (site and grid operator, building, units, general supply, heat pump, charging points,
  PV) and creates the project: single-line diagram, main supply with the meters,
  circuit pages, the cabinets with their panels and devices, bill of materials. It works
  out the meter places, selective main circuit breakers, main switches, circuits and
  module spaces without a manufacturer, then takes the parts of the manufacturer chosen
  for each role (cabinet system, selective main circuit breakers, protective devices,
  surge arrester), generic ones where it has none. Grid operator profiles (national
  rules of Germany after VDE-AR-N 4100 and the TAB 2026 with the additions of seven grid
  operators, national entries for Austria, Switzerland, the Netherlands, France and
  Spain, the areas of 93 German, 14 Austrian and 17 Swiss grid operators by postcode,
  town or region) are
  JSON data with their documents and the day they were checked; a postcode or a town
  suggests the operator, else the one serving most of the postcode's region, and an
  operator missing from the list is entered by name (a profile of the project's own with
  the national rules). The wizard reminds that the user answers for the correctness of
  the rules and the part data. The new check *Grid operator rules* compares any project's
  meter cabinets with them. Meter cabinets, panels and device roles are read typed from
  the part data; generic meter cabinets after DIN VDE 0603-1 and the selective main
  circuit breakers of Hager, Siemens and ABB join the catalogs, as do Hager's univers Z meter
  cabinets with their meter, distribution, APZ and media panels. Meter panels carry a
  mounting rail in the connection room after the meter, where the main switches go. Commands:
  `grid_settings`, `grid_operators`, `grid_requirements`, `import_grid_profiles`,
  `export_grid_profiles`, `module_fill`, `parts_company_forms --library grid_operators`, `plan_meter_cabinet`,
  `generate_meter_cabinet`, `new_project --wizard`
  ([panel layout](docs/features/panel-layout.md#meter-cabinets-the-wizard-and-the-rules-of-the-grid-operators)).
- **AI assistant** (#337): *Plugins › AI assistant* (Ctrl+Alt+I) opens a chat beside
  the page with the AI service of your choice and your own key: Anthropic (Claude),
  OpenAI, Google Gemini, Mistral, OpenRouter, Ollama and LM Studio on this computer, or
  any service with the OpenAI interface. In *Ask* mode it reads the project and answers,
  in *Agent* mode it changes it with the commands of the plugins, the project check,
  reports and exports; every change waits for your approval (once, for the chat or
  always), every request is one undo step and *Restore* goes back to before it. The
  page shown, the selection and the messages of the check go along when you choose,
  `#` names a page or device, `/` starts a prompt, chats are kept per project, and a
  message of the check or the selection can be handed to it from their menus. Keys are
  kept in the credential store of Windows, elsewhere for the session only. Agents on
  this computer (Claude Code, VS Code, Cursor, Claude Desktop with
  `openecraft-cli mcp --attach`) can use the project open in the editor through its
  MCP endpoint. Plugins add prompts, tasks for AI assistants (`Registry::prompt`,
  `prompt` of the external protocol), offered as MCP prompts and by `list_prompts` /
  `get_prompt`; the built-in ones review the project, fix its errors, explain a page,
  draw a circuit and suggest parts
  ([user interface](docs/user-interface.md#ai-assistant),
  [command line](docs/command-line.md)).
- **The editor starts on File › Start** (#260): the start page became the first page of
  the File tab and the title screen of the editor. Every start shows it without opening
  the last project (unsaved work of the last session stays open behind it; *Settings ›
  On startup › Reopen last project* brings the old behaviour back), and so does *File ›
  Close project*. The projects opened last are listed beside the demo and the example
  projects. While no project is open, the tools that need none (parts management, data
  portal, project management, project server, Vault, plugins, help) open as windows over
  it, also when they are docked in the workspace; before, they did not show. What needs
  a project is greyed out until one is open: besides the ribbon also the commands of the
  plugins (Plugins tab, *Find a command*), the project pages of *Settings* and the
  project parts of *Parts management*.
- **Cross references name the page within its section:** *Cross references › Page of
  the target* can name a target page in the section of the page the reference is on by
  its number within the section (`/19.4` instead of `/1.4.19.4` on page `1.4.14`);
  targets in other sections keep the full name, as do
  short names that are also the full name of another page and lists of locations
  (reports, PLC overview, terminal strips, position properties). *Default for new
  projects* sets it for projects created with *New project* (user setting). Command:
  `set_cross_references --page local`
  ([schematic](docs/features/schematic.md#live-cross-references)).
- **Interruption points in a chain:** the new mode *Chain* of *Interruption points
  refer to* links a potential such as `+24V` from page to page: an outgoing point
  (arrow right or down) refers to the incoming points of the next page with the name,
  an incoming point to the outgoing points of the previous page, instead of every
  other page in a long list. Command: `set_cross_references --interruptions chain`.
- **Mounting planes in the cabinet** (#297): beside its mounting plate, its door and its
  walls a cabinet takes plates on stand-offs, partitions and swing frames
  (*Layout space › View › Mounting planes*, `add_mounting_plane`). Both sides of such a
  plane carry devices, mounting rails, cable ducts and cutouts in views of their own;
  the sheet is in the 3D view, the 3D exports, the drilling pattern and the NC data, the
  stand-offs in the bill of materials (M6 stand-offs of 10 to 200 mm are in the
  catalog). Wires and cables to a device on a plane are routed in 3D round its sheet or
  through a cutout in it and through the cable ducts of the plane, so their lengths are
  those of the real way; a wire from the door runs along the door and over its hinge,
  then through the space to the plane. Cable ducts on the walls of a cabinet are ways
  of the 3D routing too. A swing frame is checked for the room it needs to swing out,
  what leaves it is led past its hinge with a loop, and *Layout space › Show › Swing
  frames out* swings it out in the 3D view with what is mounted on it. The tools
  *Layout space › Draw › Plate on stand-offs*, *Partition* and *Swing frame* place a
  plane with a click on a face of the cabinet in the 3D view; the plane selected there
  is moved, set to its distance and resized by its grips. 19-inch parts
  are mounted from the rear of a rack on its rear rails (`mount_in_rack` with `side`
  `rear`, or *Insert › 19-inch part* with the rear wall shown). The new example
  *Cabinet with a plate on stand-offs* shows it. A project that uses mounting planes is
  written in the newest file format; older versions cannot open it, and from this
  version on a file of a newer format that cannot be read says so
  ([panel layout](docs/features/panel-layout.md#mounting-planes)).
- **Wiring follows the mounting plate where it is:** in an enclosure whose mounting
  plate is not at the usual place (a maker's enclosure with its own mounting origin, an
  open assembly), the wires along the plate, the ways of the door wires, routing paths
  and reservations drawn over the plate and the heights above the floor were measured
  from the usual place of a plate. They now take the plate where it is.
- **Letters in PDF bookmarks:** the bookmarks of a PDF export, its document title and
  the names of embedded files keep letters outside Western European scripts (`ł`, `ő`,
  `ч`, `Ω`, CJK) and dashes, which readers showed as `?` or other letters; the text
  on the pages was right already.
- **Document kind of a page (`&`, IEC 61355):** a page can carry a document kind as
  the fourth part of its designation (`=F1+MC&EFS/3`). Its codes are project data in
  the structure management, in the order of the pages: DCC of IEC 61355-1 (a template
  with examples), ICC of IEC/ISO 81355-1 or a customer list. It names the page in cross
  references, PDF bookmarks, page selections (`&EFS`), title blocks
  (`{page.document}`, `{page.document.description}`, `{page.designation}`) and the
  table of contents; devices do not inherit it. The new *Page tree* chooses the levels
  of the pages grouped by structure (e.g. `=` → `+` → `&`) in the navigator, on the web
  page of the project server, in the PDF bookmarks and the table of contents; page
  numbers can count per designation (`&EFS/1` and `&EMA/1`), and *Sort pages by
  designation* orders the pages. Projects without a document kind keep file format 2;
  older versions open the others and warn that saving loses it. Commands:
  `set_page --document`, `add_page --document`, `define_structure` with aspect
  `document`, `set_page_tree`, `sort_pages`
  ([schematic](docs/features/schematic.md#structure-identifiers-iec-81346)).
- **Letter codes of the device tags (IEC 81346-2):** *Structure management › Letter
  codes* chooses how the letters of the tags are written: IEC 81346-2:2009 with one
  letter (`-Q1` contactor) or two (`-QA1`), IEC 81346-2:2019 (`-SJ1` push button) or the
  older DIN 40719-2 (`-H1` signal lamp). New devices and cables get the code of their
  class, the check *Letter codes of the device tags* reports tags that do not fit, and
  *Rename devices* renames them with all their functions. A device has its class from
  its property *Letter-code class*, else from its symbol (user symbols get a class in
  the symbol editor), else from the product group of its part, so black boxes and
  devices of the panel layout are checked too. Plugins add schemes of their own, also
  with classes of their own (`Registry::letter_scheme`, `letter_schemes` of external
  plugins). Commands `letter_schemes`, `list_letter_classes`. The symbols give the letters of the edition of 2009 instead of the
  older ones (diode `-R`, solenoid `-M`, valve coil `-QM`, brake and thyristor `-Q`,
  inductor `-R`, optocoupler and transistor `-K`); the contactor of the pump station
  example is `-Q2`
  ([schematic](docs/features/schematic.md#structure-identifiers-iec-81346)).
- **More aspects, levels and types:** pages, structure boxes and tags carry a
  functional assignment (`==`) and another aspect (`#`) too. Identifiers with levels
  (`=A1.P2`) are a tree in the structure management and in the device navigator, and
  renaming a level renames the levels below. The device navigator groups the devices
  by their type (`%`, the type aspect of IEC 81346-1:2022; `list_type_designations`):
  the type set in the device's property *Type designation (%)*, else the type number
  of its part. A device can carry further reference designations, one in each other
  structure it belongs to (*Further reference designations*, `=B2-K5`): the device
  navigator shows it there too, and the device list shows them and the own types.
  Projects that use the new aspects or letter codes are written in file format 3. New
  structure templates for a manufacturing line, a power supply system and a building.
  The website explains reference designations and the letters of the edition of 2019.
- **Auto-connect wires every pole** (#338): placing or moving a multi-pole symbol
  such as a 3- or 4-pole main contact under another one drew a wire for the middle pole
  only, because the outer poles of the wide symbol were taken to face sideways. The
  connection points on the top and bottom edge of a symbol now face up and down
  however wide it is, so every pole is connected.
- **The editor keeps the values it shows** (#365): a number field with limits put a
  value outside them back into the limits as soon as it was shown. Selecting an element
  of a title block moved it into the 400 × 32 mm area, so a cover page built as a title
  block reaching above its area lost its pictures (an image got a height of 0); opening
  an imported plot frame with a wider margin or more columns than the fields offer
  changed the frame. Positions in forms are no longer limited to the area, and no field
  of the editor, the panel layout or the part editor changes a value until it is edited;
  the limits apply to what is typed or dragged.
- **Large pictures no longer end the program:** a logo, a page image or a part picture
  larger than the graphics card takes as a texture (8192 or even 4096 pixels on old
  drivers) ended the editor, also on every start while the last project was reopened.
  Such pictures are now shrunk for the screen; prints and exports keep the file.
- **A wire from a connection point is not joined to a wire running across it** (#317):
  where terminals are staggered by one grid step, the wire from the side of one terminal
  runs across a connection point of the next. A wire drawn from that point used to
  branch off the passing wire, so both potentials became one and a connection dot
  appeared. A wire ending on the connection point of a device now belongs to that point
  only; a wire that runs across it is connected there only by a connection symbol. A
  wire end on a wire elsewhere still makes a T-connection.
- **Every cable definition line gets its own cable** (#373): after a line was drawn,
  the cable definition tool kept its cable, so the next lines across other wires were
  tagged with the same `-W` number, found no free core and renaming one of them renamed
  them all. The next line now continues the cable only while it has free cores (a cable
  chosen with *Draw another line for this cable* that is not full yet); otherwise it
  makes a new cable with the next free tag.
- **A wire number for every wire:** for pre-cut wires the wire numbering can give
  every wire between two device connection points its own number instead of one
  number per connection (*One number per wire* in the wire numbering,
  `set_wire_numbering --per wire`): a connection looped from A over B to C gets two
  numbers. The schematic, the connection list, the wire list, the checks, connection
  definition points and the number in a wire's properties follow the setting
  ([connections](docs/features/connections.md#wire-numbers)).
- **Page names several pages share:** pages of different structures may have the same
  name (`=A1/1`, `=A2/1`). A command, an export (`--page`, `--pages`), a property object
  (`page:1`) or a subproject that is given such a name refuses it and lists the full
  names, instead of taking the first of the pages; a full name several pages have (merged
  projects) is refused too. The full name of a page names it as before, and commands such
  as `set_page` now take full names too. An import of change requests (CSV or JSON) that
  gives such a name in *Pages* is refused before it changes anything.
- **Title bar of the system:** *Settings › Appearance › Use the title bar of the system*
  gives the main window on Windows and Linux the title bar of the system back. Some
  graphics drivers draw a window without it shifted, with a black edge at the top and
  left and clicks that land below the mouse pointer
  ([#339](https://github.com/nilres/OpenECraft/issues/339)). Started with
  `--system-title-bar`, the editor opens with the title bar of the system and turns the
  setting on, for a window whose clicks miss. With an Intel graphics driver up to build
  20.19 (HD Graphics 4400, 4600 and the other chips of 2013 to 2015) the main window keeps
  the title bar of the system without asking, as these drivers are known to draw it
  shifted otherwise.
- **Updates when you want them:** *Settings › Updates* chooses between *Install updates
  automatically* (as before), *Tell me of new releases, install them when I say so* (the
  status bar offers *Install update*) and *Do not look for updates* (only *File › Help ›
  Check for updates* looks). *Skip this version* passes a release over until a newer one
  is out, *Not this time* keeps a downloaded Windows setup from running when the editor
  is closed ([docs](docs/installation.md#updates)).
- **Bug reports name the system and the graphics:** the technical details give the
  version of the operating system (the build of Windows), the graphics card with the
  version of its driver and OpenGL, and which title bar the main window has.
- **Open a server project from a link:** the web editor at `…/#server=<address>&open=<project>`
  opens that project on that project server as a shared project, also with `#wiring`
  for a tablet in the workshop (`#wiring&server=/projects&open=1E62`). The address is a
  path of the editor's own site, never another server. If the project does not open,
  the dialog offers to try again, and asks for a user name when the browser has none yet.
- **Copyright notice of the symbol drawings:** the picture data of the page of a
  symbol names the copyright of its drawing (`copyrightNotice`, the line of
  `LICENSE-MIT`) beside its license; Google Search Console reported the field as
  missing ([website](docs/website.md#search-engines-and-link-previews)).
- **Distribution board overview, terminal diagram with the wiring:** the report *Distribution
  board overview* (`board_overview`) lists board by board (the cabinet a device is
  placed in, else the location of its tag) every protective device of the mains, every
  residual current and surge protective device and the main switches and switches on
  the mains as a tree – every device below the one it is fed from, so that it shows what
  a residual current device cuts off – with kind (circuit breaker, fuse, RCBO, arc fault
  detection device by the tech data `Arc fault detection: yes` of its part, …),
  type (`B 16 A`, `40 A RCD 30 mA`), phases, the residual current device protecting it,
  function text, *Spare* or what it feeds, the rooms of its circuit, its outgoing
  cables and where it is drawn; what it lists the part decides (its tech data
  `Distribution board overview: Show | Hide`, else its functions), the new device
  property *Distribution board overview* (tab *Device*) overrides it. The terminal diagram also names the devices wired directly to each
  terminal with cable and core (by default only those; a page can name all devices of
  the potential), its conductor – the outer conductor of the circuit breaker's pole a
  terminal is wired from, every N of a residual current device by its own potential –
  and the kind of its jumper, the devices as links to their page in the blue of cross
  references; a page can hide the numbers of the jumpers (`set_report_page
  jumper_numbers`) and draw the conductors in the colours of IEC 60445
  (black as printed without, the conductor written at every terminal), the jumpers lie
  on the terminals, every kind by its shape, with a legend. The new jumper kind *Busbar
  bridge* (`busbar`) is the N or PE busbar terminals sit on (PE terminals allowed, no
  jumper part); an interrupted N busbar is one busbar per section, a busbar passing a
  terminal not on it is reported, and the bill of materials counts busbars by their
  length (tech data `Busbar` of the terminal part, new part `GEN.TB-BUSBAR-10X3`).
  *Renumber jumpers 1 … n* (`renumber_jumpers`) numbers the jumpers of a strip in its order. The strip option *PE over the mounting rail* (`set_strip pe_rail`)
  connects the PE terminals of such strips of a board (the cabinet they are placed in, else
  their tags without the last product aspect); the check *Wires at terminal
  clamps* gives a hint where more wires end at one clamp of a terminal than it takes;
  the new symbol *Terminal with four connection points* (`term_4`) takes two wires a side.
  The import of Elektroplanung makes its fuse overview sheets pages of the distribution
  board overview, which replaces the report *Fuse overview* of the import (pages of it
  in saved projects open as the overview) ([#277](https://github.com/nilres/OpenECraft/issues/277)).
- **Translations of terminal texts:** "Strip" is the terminal strip, not the stripping of
  a wire, "Level" of a terminal no fill level (the measured variable of process
  engineering has a text of its own) and the saddle jumper no plug-in jumper in German,
  French, Spanish and further languages.
- **Report pages show what is wanted:** the page properties of a report page choose the
  groups shown (boards, strips … ticked one by one or as a pattern), the columns (a
  tick each; with the graphical form, chosen first, those the graphic can leave out), the
  aspects of the device tags, the tree of a report that has one and the graphical form
  or the table (`set_report_page`), each page its own; a tree is drawn with lines from
  branch to branch, texts too long for their column are wrapped (long words between
  their syllables with a hyphen, by the rules of the language). The rows of the
  distribution board overview link to their device by its cell only, in the blue of
  cross references. The page properties open as a tab beside the properties at the
  right and show the page chosen.
  *Continue on following pages* (`continue_report_page`) adds pages for the rows that do
  not fit and removes them when the rows shrink, optionally every group on pages of its
  own; a page after the first is named after it (`S3`, `S3.1`, `S3.2` …). Report blocks can follow the project the same way (*Follows the project*): they
  are generated again after every change that changes their pages, in the undo step of
  that change, and their pages stay where the user moved them.
- **The start page after discarded changes:** with *Settings › On startup › Show the start
  page* the editor no longer opens the project of the last session behind File › Start
  when its changes were discarded on closing. Unsaved work the editor kept (the window
  was not closed through the dialog) still stays behind it.

## [0.1.4] - 2026-11-29

- **Lower title blocks:** a plot frame sets the height it keeps for its title block
  (*Title block height* in the frame dialog, `set_frame --title_height`; 0 keeps the
  standard 32 mm). A one-row title block of 16 mm sits on the bottom border and the
  drawing area reaches down to it, instead of floating 16 mm higher. The check *Title
  blocks and plot frames* warns when a title block is taller than its frame keeps, and
  `list_title_blocks` gives the height of every title block and the height every frame
  keeps.
- **Installation plan pages of existing buildings from the page view:** *Start › New
  page › New installation plan page* lists the levels of the buildings that have rooms
  and adds the page of one of them, or with *All levels of …* a page for every level
  that has none yet (command `add_installation_plan_pages`)
  ([panel layout](docs/features/panel-layout.md#installation-outlets-switches-lights-and-their-circuits)).
- **Installation plan pages are edited by dragging:** with the select tool a device is
  dragged along the walls of its room or across its ceiling, a door or window along its
  wall and a wall of a room across itself, on the page itself. A door is grabbed at its
  gap, leaf or swing, and the walls of rooms that share a wall move together. What lies
  under the pointer and what was clicked is marked. The change is made in the layout, so
  the floor plan and the 3D view follow
  ([panel layout](docs/features/panel-layout.md#installation-outlets-switches-lights-and-their-circuits)).
- **Projects of Elektroplanung:** projects of the freeware program *Elektroplanung*
  (`.epr`) are opened as a project (*File › Import › Import project of another
  program…*, *File › Open*, `import_project`): the plants as functions, the sheets as
  pages, the symbols of the file as project symbols with their drawing and connection
  points, wires, busbars, terminals with their levels, references, drawings, texts and
  pictures. The title block of the file is the title block of the pages; the cross
  references and the fuse overview are report pages (device list and the new report
  *Fuse overview*). Contacts with the tag of a coil become its auxiliary functions,
  wires are joined exactly where the file names a connection, and a wire that ends on a
  reference goes on at the reference of the other sheet that points back. Sheets larger
  than their page are scaled down on request (`fit=true`): the dialog of the import says
  how many sheets do not fit and by how many percent each reaches over its drawing area
  (`import_project --inspect` on the command line). On request (`rooms=true`) the
  floor plans among the sheets become a building of the layout: a level with the
  rooms, doors and devices of each sheet, whose page is then the installation plan of
  that level and follows what is moved in the layout; the import window says how many
  rooms, doors and devices each floor plan holds. A message lists what the file
  holds and the project does not. Plugins can add importers of further project files
  (`Registry::importer`, with parameters `Registry::importer_with`, with what to know
  about a file before the import `Registry::notes`; requests `import` and `import_notes`
  of external plugins)
  ([#277](https://github.com/nilres/OpenECraft/issues/277),
  [data exchange](docs/features/data-exchange.md#projects-of-elektroplanung),
  [file format](docs/epr-format.md), [plugins](docs/plugins.md)).
- **Grips in the symbol editor:** a selected element of a symbol shows grips like the
  shapes of a page: rectangles are resized at their corners and edge middles, images at
  their corners (keeping their aspect ratio), lines and polylines move their points,
  circles change their radius. A round handle turns the element in steps of 15° (1°
  with Alt held), and the properties take the width and height of rectangles and
  images and the length of lines
  ([#329](https://github.com/nilres/OpenECraft/issues/329)).
- **Grips in the other drawing views:** the title block editor and drawn report forms
  resize rectangles, images and QR codes at their grips, lines at their ends, and turn
  lines and texts with a round handle; their properties take width, height and length.
  An outline of the field wiring is selected at its edge, moved, reshaped at its corners
  and turned. In the panel layout a selected cutout or opening, and a routing path or
  reservation selected in its list, is changed at its grips; in a room's floor plan the
  corners of the room are dragged (both walls follow) and the selected inner wall at its
  ends.
- **A dialog after every import of parts:** importing a parts file (CSV, JSON, BMEcat,
  EPLAN XML, EDZ, the ZIP package of an enclosure configurator) ends in a dialog
  instead of a box that disappears. It lists the parts and, for each of them, what it
  got: function templates, connection points, drilling pattern, picture, 2D front
  view, 3D model and the representations of its EPLAN macro, and what could not be
  read (a 3D macro without a mesh, connections missing in the symbols of a macro, a
  macro the file lacks). *Show in parts management* opens the part there. A failed
  import says why, and *Report a bug…* opens the bug report filled in with what the
  import knows about the file: its kind, the files of an archive, the versions of
  its macros and the parts with their problems; the file itself is not sent
  ([#280](https://github.com/nilres/OpenECraft/issues/280)).
- **Part models from EDZ, STEP and SVG files:** an EDZ file whose 3D macro was written
  by EPLAN 2.7 or 2.8 gave its part no 3D model; its mesh is read now. Where a part has
  no 2D front view of its own, the *Graphics* tab, the connection points and the data
  portal show the one of its EPLAN macro, as the panel layout draws it. STEP assemblies
  written by SolidWorks place their parts where they belong (they were placed the
  other way round and came out scattered). An SVG file imported as 2D front view is
  read with the transforms of its elements and groups and with its Bézier curves, and
  the view is the drawing instead of the page it lies on, so that a view exported from
  FreeCAD's TechDraw fits the part
  ([#280](https://github.com/nilres/OpenECraft/issues/280)).
- **Share links:** *File › Copy share link* copies an address of the web editor that
  holds the whole project (`…#project=…`, compressed): whoever opens it sees the
  project in the browser, with nothing uploaded, as the part of an address after `#`
  stays in the browser. The desktop editor opens such a link given as its argument;
  the command `share_link` writes one on the command line and for MCP clients
  ([user interface](docs/user-interface.md)).
- **More on the website:** common control circuits explained with the sheets of the
  example projects (self-holding circuit, direct on line and star-delta starters,
  frequency converter, electro-pneumatic control), each opening in the live demo;
  reference tables of the trip curves of circuit breakers, the utilisation categories
  of IEC 60947, cable designations after HD 361, ferrule colours after DIN 46228-4 and
  AWG to mm²; comparisons with KiCad, SOLIDWORKS Electrical and ProfiCAD; exercises for
  schools with questions, answers and solutions. Every symbol of the library can be
  downloaded for KiCad, the whole library as one KiCad symbol library, and releases
  pack it for KiCad's Plugin and Content Manager ([releasing](docs/releasing.md#kicad-packages)).
- **Parts without function templates protect:** a part from the EPLAN Data Portal
  comes without function templates, so a circuit breaker or motor protection switch with
  such a part had no rated current for the sizing of its wires, the protection and the
  check. When no part of a device has a protective template, its main part (the first
  that is no accessory) now takes the protective function of the symbol the device is
  drawn with, if it has no function templates at all; accessories and a part whose
  templates name other functions do not protect, and a fuse base without templates is
  left to its links.
- **Rated voltage and current in the parts table:** the parts table of a project has
  the columns *Voltage* and *Current*, editable there, with `table_import` and as the
  properties *Voltage* and *Current* of the part. A part from a portal without technical
  data, such as the EPLAN Data Portal, gets the rating the sizing of wires and the
  protection read from it (`16 A`, `400 V AC`); a value they cannot read (`16`) is
  refused (`400/690 V` is read), and applying a portal update keeps a rating the new
  revision does not carry.
- **PLC overview:** every input and output has a row of its own again (the rows of
  several points ended up side by side in one row), an address used more than once is
  shown in red with the cause, and a new start byte or slot of a card readdresses it at
  once. Analog inputs and outputs get word addresses (`IW0`, `IW2`, …) instead of bit
  addresses, continue the prefix and size of the card's own (`AIW0` → `AIW2`, `AID0` →
  `AID4`), are typed *Int* / *DInt*, readdressed on cards without digital points of the
  same direction, converted with the address scheme of the station and exported with
  their direct addresses (`%IW64`). A new card starts after the bytes the other cards
  use instead of at `I0.0` / `Q0.0`, and an address used twice on one card is reported
  by the check ([#311](https://github.com/nilres/OpenECraft/issues/311)).
- **Upright texts at interruption points:** the name and the cross reference of an
  interruption point can be turned, so that those at the ends of vertical conductors
  read from bottom to top along the conductor. *Turn along a vertical conductor* does it
  in the automatic placement, `place_interruption_texts` takes `along`, `label_angle`
  and `xref_angle` for a text of its own angle. The PDF, SVG and DXF exports and the
  editor draw them turned, the cross reference stays a link to its page, and projects
  without angles load as before
  ([#315](https://github.com/nilres/OpenECraft/issues/315)).
- **Terminals with one designation on several levels:** the level of a multi-level
  terminal can be set on the terminal symbol (`set_terminal` with `id` and `level`, a
  terminal number typed as `3@2`, the new field *Terminal level* of the properties,
  `level` in the project file), so that terminals with the same designation on several
  levels of a block stay separate: each is a terminal of its own in the netlist under
  its key `3@2`, the strip lists it on the block of its designation, and the references,
  the terminal connection diagram, the KiCad netlist, the search and the terminals table
  call it `-X1:3@2`. Jumpers belong to the key of a terminal, where the last symbol with
  the designation used to win, and follow it to another level. A designation takes its
  levels from the strip or from its symbols, not both; the check reports mixed levels, a
  block with two terminals on one level and levels in the file that are not 1 to 9 (they
  count as no level, as 0 does; one that is no whole number up to 255 is left out when the project
  is saved). The terminals table, `set_properties` and the properties show the key of a
  terminal and take what is written there as its key, so a bare number takes a level of
  its own back to 1; the designation of a terminal keeps a level of its own. A
  placed terminal strip takes the length of its blocks after a change of level (also
  from the terminals table), after
  `set_strip` with `order` or `spares` and `renumber_strip`, and after a new designation, a
  number of spare terminals, moving, sorting and
  renumbering in the terminal strip window, instead of spreading them over the old
  length; accessories leave it as it is, and `set_strip` with an
  order it refuses changes nothing. `symbol_json` (the answers
  of `place_symbol`, `update_symbol` and the like) always has `level`.
  For projects without levels on their symbols, reading and renaming stay as they were;
  what changes: typed input such as a terminal number ending in `@1` to `@9` right after
  a designation is a number with a level (`@1` takes a level of its own back to 1), and
  in the terminal strip window and the properties it is taken with Enter or when the
  field is left; the level field of the terminal strip window offers levels up to 9 (it stopped at 4) and
  hands its level over when dragging stops or the field is left; and the check warns
  about a block with two terminals on one level, also when the levels come from the
  strip.
- **Cross-select between the schematic and the panel layout:** *View › Cross-select
  mode* (`Ctrl+Shift+X`) keeps the selections of the page, the panel layout and its 3D
  view in step, both ways and across the windows of panes, for devices, terminals,
  wires and cables. *Show in schematic* (`Ctrl+Shift+E`, in *Layout space › View* and
  the right-click menu of the layout) goes from the layout or the 3D view to the main
  function of a device, the wires of a connection or the cores of a cable; *Show in 3D
  view* (`Ctrl+Shift+D`) and *Show in panel layout* take cables and wires too. Ctrl +
  click on a cross reference of a coil or a contact selects the contact or the coil it
  names, and a double-click on a cross reference follows it. *Settings › Keys and
  gestures › Mouse* chooses what a double-click on a device does: open its properties
  or show it in the other view. What one view deletes is no longer selected in the
  others; *Delete completely* (`Ctrl+Delete`, also in the right-click menus of the
  layout and the 3D view) deletes a device from the whole project: its functions on
  all pages, its places in the layout and its device data (command `delete_device`)
  ([#266](https://github.com/nilres/OpenECraft/issues/266),
  [user interface](docs/user-interface.md)).
- **Exchange with KiCad and FreeCAD:** a board designed in KiCad becomes a device of
  the project from its netlist (*File › Import › Import KiCad board as device…*,
  `import_kicad`): a device box with a connection point for every pin of its
  connectors, the nets of the board written at the pins, and a part with the size of
  the board. The devices and potentials of a project are written as a KiCad netlist
  for the PCB editor, the symbols as a KiCad symbol library, and KiCad symbol
  libraries (`.kicad_sym`) are read as user symbols. The panel layout is written as a
  FreeCAD macro that builds it with a named solid per device; devices moved in FreeCAD
  come back from the saved document (`.FCStd`). Both tools have a connector in the
  enterprise integration, with the review of changes and the conflict detection of
  the others ([#264](https://github.com/nilres/OpenECraft/issues/264)).
- **Several monitors:** pane menu › *Open in new window* shows a pane in a window of
  its own that moves to another monitor, maximizes and goes full screen (`F11`,
  *View › Full screen*); a window holds several panes as tabs or side by side, *Move to
  window* and *Back to main window* move them on, closing a window puts its panes back.
  *View › 3D view in new window* does it for the 3D view, *Page beside the 3D view*
  shows the page and the 3D view side by side on one monitor, *Split right* /
  *Split down* in the pane menu put any tab beside its tabs. The windows belong to their
  workspace and open where they were, also in saved workspaces and when the app starts
  again: on the same monitor with their size, maximized or full screen as they were,
  also on monitors of another scale (an upright monitor at 100 % beside a 4K monitor at
  150 %); the main window no longer opens off screen or tiny after the app was closed
  while minimized. *View › Gather windows* brings them back after a monitor was
  disconnected. The keys of the commands work in every window, *Show in 3D view* goes
  to the 3D view where it is
  ([#268](https://github.com/nilres/OpenECraft/issues/268), [user interface](docs/user-interface.md)).
- **One title bar:** on Windows and Linux the main window no longer has the title bar
  of the system above the quick access row: the row is its title bar. Dragging it moves
  the window, a double click maximizes it, *Minimize*, *Maximize* and *Close* are at its
  right end and the edges of the window resize it. The windows of panes keep the title
  bar of the system ([user interface](docs/user-interface.md)).
- **More room for the 3D view:** the door is opened with *Door open* in the row of
  buttons of the 3D view (and *Layout space › Show*), its angle is in the menu of a
  right click; the title of the panel layout's 3D view (`+CAB1 · 3D`) is drawn over the
  view and explains itself in a tooltip; the details of the current wire or item in
  the wiring and mounting assistants can be hidden
  ([#268](https://github.com/nilres/OpenECraft/issues/268)).
- **The website is easier to find:** its pages tell search engines the way to them
  (main page, section, page), the page of a symbol names its drawing as a picture that
  is free to use, and the main page names the site, the project and its screenshots,
  in the language of the page. A link to the page of a symbol, a symbol category or
  an example project shows a picture of its own in chats and social media: the
  symbol, or the first schematic page. The sitemap names the day a page last changed,
  and with a key (`OPENECRAFT_INDEXNOW_KEY`) the Docker image tells Bing, Yandex and
  other search engines of changed pages at once (IndexNow). `llms.txt` lists the pages for
  language models, an address without a page gets one that leads on, in the language
  of the browser, and the site and the web editor have a `favicon.ico`. The web editor
  has a title and a preview of its own for search results and links, a `robots.txt`
  and, with `OPENECRAFT_SITE_URL` of its Docker image, its canonical address
  ([website](docs/website.md#search-engines-and-link-previews)).
- **Cross references are followed in the editor:** Ctrl + click on a cross reference
  (the key that opens links) opens the page it names; the reference of an interruption
  point selects and centres its counterpart. While the key is held, the pointer is a
  hand over a cross reference. Until now only the PDF export linked them.
- **Ferrules for AWG wires and more colour codes:** a wire end gets the smallest
  ferrule that takes its cross-section instead of none where the size is not one of
  the catalog: 14 AWG or 2.08 mm² the ferrule of 2.5 mm², 18 AWG the one of 0.75 mm².
  Cross-sections are read in AWG (`14 AWG`, `AWG 2/0`) and kcmil too; before, `14 AWG`
  was read as 14 mm². The ferrules go from 0.14 to 50 mm² and come in the colour codes
  DIN 46228-4 (the colours of UL 486F), NF C 63-023 (French) and the special colour
  series (*Ferrule colour code* in the panel layout settings,
  `set_ferrules --color_code`). The new check *Ferrule sizes* names the wire ends no
  ferrule fits, which were left out of the bill of materials without a word; an end
  chosen *Bare conductor* is not reported. The examples keep their conductors above
  16 mm² bare, as they were
  ([#288](https://github.com/nilres/OpenECraft/issues/288)).
- **Undo no longer crashes the Buildings pane:** undoing or redoing the placing of an
  installation device while the tab *Electrical installation* was open crashed the
  editor, because the pane read the circuits of the netlist of the state before. The
  project is now analysed again right after *Undo* and *Redo*.
- **Discord server:** the community of OpenECraft meets on its Discord server
  ([discord.gg/hC4FRJt2fk](https://discord.gg/hC4FRJt2fk)) to ask questions, show projects and talk with
  the developers. The README, the issue chooser of GitHub and the website link it:
  a card on the main page and *Chat on Discord* in every footer, set by `community`
  of `config.js` (`OPENECRAFT_COMMUNITY_URL` of the Docker image; empty hides the
  links) ([website](docs/website.md)). New releases and videos are announced in its
  `#announcements` channel ([releasing](docs/releasing.md)). The editor has a
  Discord button beside *Report a bug*; its cross hides it, *Show the button of the
  Discord server* in the settings shows it again.
- **Own end brackets on terminal strips:** an end bracket part in the parts list of a
  terminal strip (product group `End bracket`) is the one the strip's automatic end
  brackets use, with its width and 3D model, in the panel layout, the glTF export and
  the bill of materials. Fixed: they always took `GEN.EB-35` from the tech data of the
  terminal parts ([#291](https://github.com/nilres/OpenECraft/issues/291)).
- **Bill of materials sums each currency:** when the parts of a project are priced in
  several currencies, the bill of materials ends with one sum per currency, each
  naming its currency (`8.86 EUR`, `10.00 USD`), in every format of the report. Fixed:
  all totals were added up into one sum without a currency
  ([#287](https://github.com/nilres/OpenECraft/issues/287)).
- **DXF downloads out of the search index:** the Docker image of the website sends
  the DXF drawings of the symbols with `X-Robots-Tag: noindex`; a search engine
  fetched each one and listed it as a page it does not index
  ([website](docs/website.md#docker-image)).
- **Insert center finds abbreviations:** the search also finds symbols, macros, devices
  and unplaced functions by common abbreviations and synonyms of their names, such as
  `RCD`, `RCCB` or `FI` for the residual current device, `MCB` or `LS` for the circuit
  breaker, `SPD`, `PSU`, `PLC` or `VFD`, also in translated names and part descriptions
  (*Fehlerstromschutzschalter*); the tooltip of an entry lists its keywords
  ([#273](https://github.com/nilres/OpenECraft/issues/273)).
- **Devices on the door shown in 3D:** *Show in 3D view* centres the view on a device
  on the door where the opened door holds it, also in the mounting assistant. Fixed:
  the door opened, but the view was centred on where the device is with the door closed.
- **Colours of part models in the glTF export:** a part's 3D model painted in several
  colours keeps them in the glTF file, a primitive with its material per colour,
  instead of one colour for the whole device; the drives of machines keep theirs too
  ([#290](https://github.com/nilres/OpenECraft/issues/290)).
- **Thermal simulation of an open mounting assembly:** an assembly without enclosure
  walls is no longer calculated as a closed box. Its plate stands in the room air: the
  heat map has only the plumes rising above the devices, no warmer inside air and no
  stratification, the climate calculation asks for neither cooling nor heating, and
  the hot spot of the checks is told against the room air. `panel_thermal` gives the
  model it used (`enclosure` or `open_assembly`), `climate` gives `open_assembly`
  ([#289](https://github.com/nilres/OpenECraft/issues/289)).
- **Close project:** *File › Close project* (Ctrl+Shift+F4) closes the open project,
  asks to save unsaved changes first, releases the pages of a project of the project
  server and closes its schematic pages, panel layouts and tool windows: the start page
  is left alone, and the commands that need a project wait until one is opened or
  started ([tutorial](docs/tutorial.md#1-a-new-project)).
- **Door opening angle and orbit direction of the 3D view:** the door of an enclosure
  opens as far as chosen, from 90° to 180°, beside *Open door* / *Close door* and in
  *File › Settings › Appearance*, so that it no longer blocks the view onto the
  mounting plate. The settings also invert the direction a drag orbits the 3D view,
  to the side and up or down. Both are kept like the other user settings
  ([user interface](docs/user-interface.md)).
- **Buttons for the view settings in the 3D view:** a row of buttons at the top of the
  3D view switches the settings of *Layout space › Show* at a click: wires, duct fill,
  heat map, open cable ducts, walls in front, line-up and all enclosures, for a room
  also the ceiling, open walls, installation zones, PV modules and the whole building.
  *File › Settings › Appearance › View buttons* hides the row. The *Show* group folded
  in a narrow ribbon has an eye as its icon instead of the wire symbol of *Wires*.
- **Typing the length of a rail or duct:** the length of a mounting rail or cable duct
  and of a wall in the panel layout is applied when the field is left or Enter is
  pressed, no longer at every key, and a length below the cross-section no longer turns
  the rail or duct round (typing `100` gave 10 mm, [#259](https://github.com/nilres/OpenECraft/issues/259)).
- **Semiconductor components:** diodes, LEDs, transistors, thyristors, triacs, optocouplers
  and the bridge rectifier have a category of their own in the Insert center and the
  function definitions instead of being listed under *Passive components*; the diode of
  the shipped catalog is in the product group *Semiconductors*.
- **Wires and cables without cable ducts are tied into bundles:** in a cabinet without
  cable ducts on its mounting plate, and in a room without cable trays, the 3D routing
  lays thin wires and cables that go the same way together, as a bundle held by cable
  ties, instead of each on a way of its own a cell beside the next, and keeps them to
  the mounting plate (the back) and the side walls of the cabinet where it can.
  Clearances and bend radii are kept as before; conductors thicker than a quarter of a
  cell of the routing grid keep a way of their own. The 3D view draws the bundles with
  their cable ties, the bundle list and `list_routing` count them. Cabinets and rooms
  with cable ducts are routed as before
  ([panel layout](docs/features/panel-layout.md#3d-routing)).
- **Drag and drop from the Insert center:** a symbol, device or unplaced function
  dragged from the Insert center or the navigator onto a schematic page is placed there
  once, and the tool in use stays (a click still starts a place tool). Symbols can also
  be dragged from the tile view. Fixed: dropping a symbol placed nothing.
- **Installation plan pages:** a new page type prints the installation of one level of
  a building, or of some of its rooms, with the column and row strips of the frame: the
  walls of its rooms with doors and windows, the room names, the cabinets
  and distribution boards standing in the rooms (distribution board symbol with their
  name), the devices
  with their installation symbols (turned towards their wall) and tags, the connections
  of the circuits and a legend of the circuits in their colours, at the scale of the page
  (cut off at the edge of the drawing area) or fitted onto it; in the PDF a symbol links
  to the installation page of its circuit.
  *New installation plan page* in the tab *Electrical installation* of the *Buildings*
  pane, the page type in the *Page properties*, `add_page kind=installation_plan` and the
  options `tags`, `circuit_colors`, `connections`, `room_names`, `rooms` and `tag_parts`
  (the aspects of the device tags shown, e.g. only `-X1.6` of `=SD1+F1-X1.6`), `legend`,
  `legend_at`, `room_descriptions`, `tag_size`, `room_size`, `legend_size` (font sizes in pt),
  `symbol_scale` and `cabinet_scale` (symbol sizes in %) of `set_page` (only on
  installation plan pages, rooms only of the page's level, all options checked before
  any is set);
  rooms show the description of their location identifier (*Description* in the room's
  properties); long legend texts are wrapped inside their column (a word too wide by
  characters) so that they stay inside the frame, a legend above or below the plan takes
  at most half of the page and notes the circuits that do not fit; devices of circuits
  the legend does not list stay black; the caption writes the scale as the page
  properties do (`1 : 50`)
  ([panel layout](docs/features/panel-layout.md)).
- **Plan symbols from the symbol library:** installation plan pages and the site plan draw
  every device with a symbol of the library (IEC 60617-11), turned towards its wall: the
  plan symbol of its part (*Plan symbol* in the part's mounting data, `set_plan_symbol`,
  `plan_symbols`) or the one of its kind and subgroup, chosen by whole words of its
  subgroup, number and description (two-way, intermediate and blind
  switches, dimmers, double socket outlets, wall and recessed lights …). 23 new
  installation symbols: single, triple, switched, splash-proof and CEE socket outlets,
  intermediate, series and blind switches, wall, recessed, spot and emergency lights,
  device connection, data and antenna outlets, heating element, room thermostat, motor,
  fan, door intercom, bell, smoke alarm and window contact
  ([symbols](docs/features/symbols.md)).
- **What's new and version history:** at the first start after an update the editor
  shows the new features of the versions since the one used last in the window *What's
  new in OpenECraft*. *File › Help › Version history* (also on the Help tab) shows the
  changes of every version again in the Help pane: one page per version, grouped by
  series, with an overview of all of them ([user interface](docs/user-interface.md)).
- **MCP tools say what they do:** every tool of the MCP server has a title and the
  annotations `readOnlyHint`, `destructiveHint` and `openWorldHint`, so that a client
  knows which tools only read (`list_…`, `get_…`, `check`, `parts_search` and others),
  which may change or remove what is there and which reach the parts server, Autodesk
  Vault or an external plugin, and asks its user accordingly. An external plugin says it of a
  command with `effect` (`read`, `add` or `change`) in its answer to `describe`
  ([plugins](docs/plugins.md)).
- **Searching enclosures:** the *New enclosure* dialog searches the enclosures of the
  parts database, the project and the shipped catalogs by text, enclosure system,
  manufacturer, wall or floor mounting, width, height and depth, and the field widths
  and rows of meter and distribution cabinets, sorted by part number or size; a double
  click creates the enclosure. The navigator *Enclosures and rooms* opens it from its
  context menu, on a room for an enclosure standing in it.
- **Enclosures dragged into the navigator:** an enclosure dragged from the parts
  management or the data portal into *Enclosures and rooms* is created at once, in the
  room it is dropped onto; one only on the parts server is imported first.
- **Accessories dragged into an enclosure:** an accessory dragged from the parts
  management over the 2D or 3D view of an enclosure highlights where it fits: the free
  fields of a meter cabinet for its distribution panels (such as the Striebel & John
  FV17), the faces for other accessories of the enclosure, the placed devices for an
  accessory of their part. Dropped there it is placed, or added to the device. New
  command `fitting_places`. A distribution panel comes with a mounting rail for each of
  its rows, so devices can be placed in it.
- **Imports merge into known parts:** an EDZ file of the EPLAN Data Portal (or an EPLAN
  parts XML, an enclosure package) whose part is already in the database, on the parts
  server or in a shipped catalog is merged into it instead of replacing it, found by
  its number or its order number: the import's values win, the catalog's part data
  such as fields and rows stay.
- **ABB's EDZ files:** EDZ files packed as ZIP archives (as ABB publishes its EPLAN
  data, such as the Striebel & John ComfortLine cabinets and panels) are read; large
  imports go to the parts server in several requests, files larger than it takes are
  left out and named. The distribution panels of the Striebel & John catalog have
  their number of device rows and the row spacing of ABB's data sheets.
- **Enclosures of any maker:** parts of EPLAN's product group *Enclosure* are
  enclosures of the panel layout, such as ABB's cabinets missing from the catalog;
  enclosures of the EPLAN Data Portal get their size, enclosure system and a missing
  mounting plate from their description (tested with Rittal VX25, TS 8, AX and KX).
- **STEP models of CADENAS:** STEP files that give a part its solids through a further
  representation, such as the CAD models of Rittal's enclosures, are assembled as
  they are meant to be instead of each solid at its own origin.
- **Accessories of the EPLAN Data Portal:** a part of the portal lists its accessories,
  and its details show them with their description, maker and product group.
- **Double doors:** an enclosure's door can have two leaves, each hinged at its outer
  edge; the devices on the door open with their leaf in the 3D view and their wires run
  over its hinge, a rail or duct over the joint (and a maker's door in one piece) cut
  there. Each leaf is drilled as a sheet of its own: the drilling pattern, the
  NC data and the CNC programs take it from its own corner, a straight cutout over the
  joint is cut on both leaves, and the configuration for the enclosure maker lists the
  leaves and the leaf of everything on the door. The ComfortLine A cabinets of
  Striebel & John with three to five field widths and the univers cabinet FR25S2 of
  Hager have theirs.
- **Order of the navigator:** the rooms, enclosures and buildings of the navigator are
  dragged to change their order; a bayed enclosure moves within its line-up (bayed
  again) or with it, a room onto the level of the room it is dropped next to.
- **Panels of meter cabinets as they are built:** a distribution panel such as the FV17
  is a frame on brackets with its rails behind a plastic cover with a slot for each row,
  the other panels of the field grid too; the cover can be taken off, also of all panels
  of an enclosure or of the project at once (*Layout space › Show › Plastic covers off*).
- **Joining frames in their openings:** the insulating frame CZ3 that joins two
  Striebel & John cabinets goes only into the openings of their side walls made for it;
  it is drawn with its flange and collar (a busbar connector with its busbars), and an
  enclosure is attached at it from its context menu.
- **Mounting plate from its model:** the part editor reads the separate model of an
  enclosure's mounting plate (such as Rittal's `CAD_MPL` files) and gives the enclosure
  a plate of its size, centred.
- **Project templates with parameters:** *New project from template* lists the bundled
  templates beside those of the user, which *Save as project template…* now keeps in a
  templates folder shared with the command line (in the browser in the editor's
  storage); a template of the user with the name of a bundled one takes its place, and
  *Edit template* opens one to change it. A template can ask for parameters and work
  out further values with formulas, which fill `{NAME}` placeholders in the project,
  and leave out pages by a condition (pane *Master data › Template parameters*). New
  bundled templates: *Motor starter direct on line*, *star-delta* and *reversing*,
  sized from the motor power (7.5 kW: 14.6 A, motor protection switch 10 - 16 A,
  contactor, cross-section, catalog parts) with optional report pages. Command line and
  MCP: `list_project_templates`, `template_values`, `new_project --values`,
  `save_project_template`, `delete_project_template`, `--templates`
  ([project templates](docs/features/schematic.md#project-templates)).
- **Plugins build report pages and reuse the start page:** the plugin documentation shows
  how a page kind is written in a project (`{"Report": "terminal_diagram"}` for a report
  page), and a project a plugin or a file gets wrong is refused with the place of the
  mistake (`pages[2].kind.Report: …`). A command that builds a set of pages fills the
  empty start page of a new project instead of adding a second page `1`
  ([plugins](docs/plugins.md)).
- **Wires to the door stay while it turns:** opening or closing the enclosure door in the
  3D view keeps the wires laid out side by side; the part on the door turns with it,
  the part inside the enclosure stays and the short piece over the hinge bends between
  them. Before, the wires in the ducts fell onto one line during the turn, so that some
  of them seemed to disappear (#270).
- **Wires stay on mirrored and turned devices:** mirroring a symbol in the schematic
  (key M, *Mirror*) takes the wires at its connection points along and keeps them
  square, as rotating did; where the mirrored symbol still has a connection point, the
  wire stays. *Rotate left*, *Rotate right* and *Mirror* in the properties of a symbol
  and `update_symbol rotation=… mirror=…` move the wires too, instead of leaving them
  where the connection points were.
- **A straightened wire is one wire:** when moving wires, symbols or a wire end makes
  a step of a wire disappear, the pieces in a line are joined where nothing else
  connects and pieces of no length are removed, so the wire has one segment and moves
  as one again (editor, arrow keys, *Move by*, `move_items`, `move_wire_end`). A wire
  drawn in line with another, continuing it, joins it the same way (wire tool,
  `add_wire`, `connect`, `route`). Pieces in a line the edit did not change stay
  apart; *Join collinear wires* joins those.
- **Checksums as `SHA256SUMS.txt`:** a release carries the checksums of its files as
  `SHA256SUMS.txt` too, the name launchers of other projects ask for; `SHA256SUMS`
  stays ([releasing](docs/releasing.md)).
- **Command parameters named like an option:** on the command line, a parameter of the
  command after its name is no longer taken as the option of the same name:
  `parts_connect --kind Eplan --token <token>` connects with that token instead of
  answering "access denied", and `vault_download --version <id>` passes the version
  instead of showing the program's version. Before the command, `--token` and
  `--version` stay the options they were.
- **Contact images of 3-pole main contacts:** below a coil, the contact image moves
  right far enough for its widest designations, so that `1 3 5` of a main contact no
  longer runs over the wire leaving the coil.

## [0.1.3] - 2026-11-23

- **Mounting rails in 3D:** a rail of the panel layout shows its real profile instead of
  a flat box: a top-hat rail its flanges, walls and web, perforated with a slot every
  25 mm along its whole length; a G rail its high and low side. 3D exports carry the
  profile too.
- **Rails screwed or riveted:** a mounting rail is always fixed to its face, chosen in
  its properties (*Fastening*: tapped hole, through hole with nut, rivet nut, the new
  *Blind rivet* or weld stud; `set_panel_item fastening=rivet`), never clipped or glued.
  Its fixing points lie in the slots of a perforated rail, the 3D view shows the screw
  or rivet heads, and the bill of materials lists the screws or blind rivets.
- **Drilling pattern:** the report *Drilling pattern* lists every hole and cutout of
  every face with its letter, its dimensions from the bottom left corner of the face (as
  the NC data), size, thread and operation. A *Drilling pattern* page of an enclosure
  (*New drilling pattern page*, `add_page kind=drilling enclosure=+CAB1`, also
  `kind=mounting`) draws its faces with ordinate dimensions and the legend of the kinds.
- **Door devices in 3D:** indicator lamps, pushbuttons, the emergency stop, selector and
  key switches and the buzzer show their bezel, lens, button, mushroom, knob, key or
  dome in front of the door (part data `Outside`: how far they stand out of it), their
  holder and contact or lamp block behind it.
- **Switchboard meters:** analog ammeters and voltmeters (72 and 96 mm, dial with scale
  and pointer) and digital ones (LED display) with their models; the doors of the pump
  station cabinets show the supply voltage and the currents of both pumps.
- **Heater, thermostat and rail socket in 3D:** the enclosure heater shows its finned
  heat sink and the fan behind its grille, the enclosure thermostat its red (heating) or
  blue (cooling) dial with its scale, the socket outlet for mounting rails the round
  type F socket in its front.
- **MCP server without an installation:** every release has the MCP server as an MCP
  bundle per platform (`OpenECraft-MCP-<version>-windows-x86_64.mcpb`,
  `-linux-x86_64.mcpb`, `-macos-universal.mcpb`), which Claude Desktop and other clients
  install with a double click; it asks for the project folder and the tools to offer.
  A published release enters the bundles in the official MCP Registry as
  `io.github.nilres/openecraft`, from where other directories and clients list the
  server ([command line](docs/command-line.md)).
- **Wall cabinets of Striebel & John with their panels and accessories:** the catalog
  `striebel_john` has the ComfortLine A wall cabinets of 5 to 9 rows and 1 to 5 field
  widths (A15 to A59, among them the A37, 2CPX052032R9999) and 380 parts that fit them;
  a cabinet lists the panels of its height that are not wider than it is: distribution,
  media, meter, blind and mounting plate panels, among them the complete, wired meter
  panels for electronic meters (BKE-I) and for 3-point mounting with 1 to 6 meter
  places on 1 to 3 field widths, conversion kits and combination sets, EDF
  profile rails, doors, locks and handles, flanges, joining sets, the trim frame for
  flush mounting, N/PE terminals, busbar connectors and feed-in housings, with their
  EAN and list prices.
- Sheet wires can be bent between fixed terminals, reshaped with a midpoint handle, printed and straightened again. The CLI and MCP expose the curve through the wire properties.
- **Zooming in 3D stops at what is under the pointer:** the wheel, a pinch and the key
  for closer zoom in on the solid face under the pointer (a device, the mounting plate,
  the back of the enclosure, a wall of a room), coming ever closer to it but no longer
  through it; walls seen through and hidden walls in front are zoomed through as before.
- **Control points of wires, cables and tubes:** right-click a route over the mounting
  plate, on a wall of a room or in the 3D view and *Add control point*, then drag the
  point; the route is searched again through its control points, keeping its bend
  radius and clear of everything (a wire with control points is routed in 3D instead of
  in the cable ducts). A point the route cannot be led through (in a device, outside
  the enclosure, too tight for the bend radius) is an error, drawn in red, and the route
  is laid without its control points; the status line tells the result. Only the
  route whose control points changed is searched again at once (an arc runs round the
  point meanwhile), the whole routing follows in the background. The front view of a
  room now shows the routed wires, cables and tubes seen from the face. Commands `add_control_point`,
  `move_control_point`, `remove_control_point`
  ([3D routing](docs/features/panel-layout.md#3d-routing)).
- **Resize on the page:** a selected rectangle, ellipse, image, structure box or device
  box shows grips at its corners and edges, dragged on the grid to change its size
  (images keep their aspect ratio, the connection points on a moved edge of a device box
  go with it); lines, polylines, polygons and dimensions show grips at their points,
  circles at their radius, arcs at both ends
  ([schematic graphics](docs/features/schematic.md#schematic-graphics), #217).
- **Turn to any angle:** a selected shape, image or text shows a round handle above it,
  dragged to turn it about its middle in steps of 15° (1° with Alt), with the angle
  shown beside the pointer; rectangles, ellipses and images keep an angle (*Rotation*
  in their properties) and their grips follow it. A quarter turn (*Rotate*) keeps the
  size of an image instead of stretching it.
- **Sizes and a drawing scale:** the properties of a shape show its width and height,
  length or radius, typed to change it; a page has a scale (*Page properties › Scale*,
  `set_page scale`, 1 : 50), in which the sizes of its shapes are shown and its new
  dimensions measure.
- **Layers for other projects:** the Layers pane exports the layers with their settings
  (visible, locked, printed, colour) and imports them into another project; settings
  schemes (*Export settings…*, `export_settings`) carry them too.
- **Devices that fit their busbar system:** the check *Busbar systems* warns about a
  device made for another centre distance than the bars it sits on (mounting
  `Busbar 60 mm`) and about one that does not reach all of them. The 3-pole busbar
  systems of the catalog are wide enough for their 60 mm centre distance (150 mm), and
  example 11 has its NH fuse switch disconnectors on a 60 mm system, the supply
  terminals one on each bar. The Hager NH fuse switch disconnectors (LT) and strips
  (LVSG) and the busbar terminal KS30C have the sizes of their data sheets
  ([panel layout](docs/features/panel-layout.md)).
- **Videos on the website:** the new page `videos/` lists the videos of the project's
  YouTube channel with their pictures, and the start page and every footer link it and
  the channel. The server of the site fetches the list and the pictures four times a
  day (`installer/docker/website-videos.sh`, `OPENECRAFT_VIDEOS_CHANNEL`,
  `OPENECRAFT_VIDEOS_INTERVAL`); a visitor's browser reaches YouTube only by following
  a link ([website](docs/website.md#videos)).
- **More of the website to find:** every symbol of the library has a page of its own
  (`symbols/no-contact/`, …) with its drawing to download as SVG and DXF, its data and
  the other symbols of its category, in English, German, French and Spanish. The
  documentation of the site (tutorial, installation, features, command line, plugins,
  servers) is translated into German, French and Spanish (`docs/de/`, `docs/fr/`,
  `docs/es/`). New reference tables: the letter codes of IEC 81346-2, the wire colours
  of IEC 60204-1 and IEC 60445 and the IP ratings of IEC 60529. New tools that run in
  the browser with the calculations of the editor: cable size, short-circuit current
  and the fill of wiring ducts and conduits, and the DXF and DWG viewer as converter
  pages (DWG to PDF, DXF to SVG, DWG to DXF)
  ([website](docs/website.md#pages-the-build-writes)).
- **The installation in the schematic:** a socket outlet, switch, light or heating
  element put into a room of the floor plan for a protective device goes into the
  schematic: a device with its part on the installation page of the circuit, drawn
  with a cable from the device before it. The circuits in the *Buildings* pane are read
  from the schematic, with the devices behind each protective device (through switches,
  contacts and terminals), their connections and cables; the lengths are those of the
  3D routing (estimated until routed). Devices drawn in the schematic by hand are placed
  with a click, or take an outlet, switch or light placed before. Heating elements
  (panel heaters, towel radiators, infrared ceiling panels) are put in like the other
  devices. They are also placed with a click on a wall or the ceiling in the 3D view
  (*Insert › Outlets, switches, heating*, with the protective device chosen at the top
  of the menu, whose list now fills its height). In a net with several cables each
  connection now takes the cable of the
  wires at its connection points. Commands `place_installation`, `list_circuits`,
  `place_circuit_device`, `write_circuit_cables`
  ([installation](docs/features/panel-layout.md#installation-outlets-switches-lights-and-their-circuits)).
- **Installation of a house:** circuits branch at junction boxes (each device's cable
  comes from the device chosen, *Cable from*, `from`; the cable keeps its source and
  target, which its connections and 3D route follow), three-pole protective devices
  feed CEE socket outlets, cooker connection boxes and three-phase heaters, data and
  antenna outlets and smoke alarms are placed without a circuit, a point outside a room
  puts the device on the outside of its wall, and `place_installation` takes the device
  tag, mounting height and the cable's tag, type, part, cores, cross-section and a known
  length. `place_cabinet_device` puts a device into a distribution board with the size of
  its part. CEE socket outlets, junction box lids, device connection boxes, smoke
  alarms and sauna heaters have their own 3D models. After placing, the status says
  whether the device went into the schematic and with which cable; one placed without a
  protective device goes in later with *Put into the schematic* in its properties. Fixed: with two or more devices on a breaker the first cable was missing
  from the circuit and its cores were counted on the next one; a residual current
  device behind a feeder counted as protecting the feeder and all its other circuits;
  a two-way switch was drawn as an auxiliary contact without a main function (now a
  manually operated changeover switch, symbol `co_man`); `tag` was ignored without
  `breaker` and the mounting height on the outside of a wall; a junction box counted as
  a load of 16 A in the cable sizing (now it passes on the loads of the cables leaving
  it). A two-way switch fed from another one makes a two-way circuit, with intermediate
  switches (`GEN.SW-INTER-UP`, symbol `co_inter`) between them for more switching
  points: the installation page joins their travellers, and a light without `from`
  hangs on the last switch, which also takes the lights placed before it (other devices
  stay where they are fed from; a switch after a closed pair starts a circuit of its
  own). The cables
  between the switches have four cores and carry the neutral and the protective
  conductor on to the lights; the next switch is drawn on the page of the one before.
  A blind switch is no two-way switch. The spare traveller of a two-way switch working
  alone is left free on purpose: connection points named in the new function property
  *Unused connection points* (`function.unused_pins`) are not reported as open; those of
  an intermediate switch without a last switch stay open. A junction box passes on only
  the loads behind it (cables starting there, known by their source); a single-phase
  load behind a box on a five-core feeder is computed single-phase.
- **Placing in the 3D view:** a click on a wall or the ceiling of a room places the
  part there, also outside the installation zones: near its mounting height it goes at
  that height, farther off at the height clicked. While placing, the part is shown
  see-through where it would go. Delete removes what is selected in the 3D view; a right
  click opens a menu with *Delete* and *Properties*. While the 3D routing is searched
  again after a change, the 3D view says so. A full installation page is continued on
  a new page after it (from the twelfth single-phase device of a circuit the devices
  were left out of the schematic before).
- **CEE sockets of Mennekes and a cooker connection box of Merten:** the catalogs
  `mennekes` (CEE wall sockets 27005, 5515 and 7233 with circuit breaker and RCD; 16 A
  and 32 A, 5 poles) and `merten` (cooker connection box 520427 for flush mounting), in
  the installation menu for three-phase circuits.
- **Junction boxes of Spelsberg with WAGO connectors:** the catalogs `spelsberg`
  (junction boxes Abox 025-L to 350-L) and `wago` (splicing connectors 221 and 2273). A
  Spelsberg box placed on a wall hangs there as an enclosure of the room, opened and
  routed into like any enclosure, with a WAGO 221-415 inside that is its device (a
  connector per conductor in its parts).
- **Cable glands for new cables:** a cable that leaves a cabinet and finds no free
  cable gland gets one of its size (*Add cable glands for new cables* in the enclosure
  properties, `set_auto_glands`; on by default): in the roof for a device in the room
  the cabinet stands in, in the bottom for one in the field or of a cabinet hanging on
  the wall; where that face is full, in the next face the cable can leave through
  (bottom or roof, then the sides and the rear; not a side against the next cabinet of
  the line-up nor the sides of one less than 150 mm deep, not the rear of one hanging
  on the wall or standing against it, its bottom only for a place below it, measured as
  the routing heads for it: in the room or in a cabinet there, or the wall penetration
  to another room). A cable that finds no free place is
  reported with its cabinet and why (`glands_missing`, `missing`). *Add the missing
  ones* (`add_cable_glands`) adds them for all cables at once.
- **Smaller rooms from floor plans on paper:** *Smallest room* (`min_room`) sets the
  smallest room kept by the detection (1 m² before: a WC or a closet was lost).
- **Narrow lettering:** texts have a width factor, drawn so on screen and in the SVG,
  PDF and DXF / DWG exports (`add_text`, `update_text` with `width_factor`).
- **Coloured frame artwork:** a coloured logo in the artwork of a plot frame keeps its
  colours.
- **Lights and heaters in 3D:** ceiling lights, downlights, wall, panel and emergency
  lights, panel heaters, towel radiators and infrared heating panels get generated 3D
  models instead of plain boxes.
- **Floor plan on paper in the room's floor plan:** the scan or drawing under a level
  is drawn under the floor plan of each of its rooms too (*Show › Floor plan on
  paper*).
- **Buildings pane in tabs:** *Site*, *Building*, *Roofs*, *Earthing*, *Floor plan on
  paper* and *Electrical installation*, each with the site plan.
- **A website with more to find:** the build of the website now writes a page for
  every category of the symbol library with the drawings of its symbols, a page for
  every example project with its sheets, its PDF and a link into the live demo, the
  documentation (tutorial, installation, features, command line, plugins, servers)
  and the release notes with an Atom feed (`news/feed.xml`), beside new pages with
  questions and answers, guides (terminal diagram, wire list, bill of materials, DXF
  and DWG export) and comparisons with single products. Three tools run in the
  browser with the code of the editor, nothing is uploaded: a voltage drop
  calculator, a DXF and DWG viewer and converter (SVG, PDF, DXF, DWG) and a viewer
  for EDZ and other parts files (CSV, JSON). *Copy link* in the demos writes an
  address that opens an example at a page, a place of the panel or a report
  (`?example=conveyor&page=3#studio`), and the first screen shows a screen recording of the
  demos when the build is given one, and the stars and contributors of the repository,
  which the Docker image of the website asks GitHub for every hour. New crate `openecraft-site`
  ([website](docs/website.md#pages-the-build-writes)).
- **Less for a search engine to complain about:** the Docker images of the website
  and the web editor send the license files with `X-Robots-Tag: noindex`, the page of
  the web editor has a description, and the documentation says how the reverse proxy
  redirects `www.` to the address of the site
  ([website](docs/website.md#docker-image)).
- **The public parts server is preset:** the editor's data portal, the parts manager
  and the command line connect to
  [parts-server.openecraft.org](https://parts-server.openecraft.org) until another
  server is entered (before: `http://127.0.0.1:8090`); the privacy notices name it
  ([public parts server](docs/parts-server.md#public-parts-server)).
- **Reports found by their standards:** the filter of the *Reports* pane (and of the
  website, `list_reports` with `search`) also finds a report by the standards it
  follows, ignoring spaces and dashes: `VDE 0100 600` or `IEC 60364-6` find the
  inspection and test report, `ISO 13849` the safety functions. Plugins give their
  reports search terms with `keywords`.
- **Installation plans:** socket outlets, switches and lights (new generic ceiling
  lights, downlights and wall lights, in the schematic with the new symbol *Luminaire*:
  L, N and PE) are put into the rooms with a click on the floor plan of a level
  (*Buildings* pane) and drawn there with the symbols of installation plans. The cable
  lengths and the voltage drop from the supply (feeder cables to the board, cable
  reactance) of the final circuits are worked out, checked against the rule sets and
  written into the cable list. Report *Installation circuits*, check *Installation
  circuits*, plugin `installation` (`list_breakers`)
  ([installation](docs/features/panel-layout.md#installation-outlets-switches-lights-and-their-circuits)).
- **Floor plans on paper under the levels of a building:** a scan or drawing (PDF,
  PNG, JPEG, TIFF, …) goes under a level in the *Buildings* pane, to scale (measured on
  a dimension of the drawing) and in place; *Find rooms* finds the walls, doors,
  windows and rooms in it and *Make rooms* makes them rooms of the level with their
  doors and windows. Commands `import_floor_plan`, `set_floor_plan`,
  `calibrate_floor_plan`, `detect_floor_plan`, `trace_floor_plan`
  ([floor plans on paper](docs/features/panel-layout.md#floor-plans-on-paper)).
- **Inspection and test report (IEC 60364-6 / DIN VDE 0100-600):** a report of the
  initial verification of the installation, filled in from the schematic: every
  protective device fed from the mains is a circuit, with its description, cables,
  cross-section, tripping characteristic and rated current, the residual current
  device protecting it (type, selective or not, rated residual current) and the
  highest loop impedance that passes (TN: U0 / Ia or U0 / IΔn; TT: 50 V / IΔn; IT:
  the second fault). What the project does not give is marked *missing*, not
  assumed. The results measured on site (protective conductor, insulation with its
  test voltage, loop impedance, voltage drop, RCD tripping current, tripping times at
  IΔn and 5 × IΔn, contact voltage, polarity, phase sequence, function test, tester,
  date, instrument, remark) are checked against the limits. The power supplies and
  transformers are the sources of SELV, PELV and separated circuits, with their
  insulation and the highest voltage of SELV and PELV. The report adds its data
  (client, site, installer, reason, inspector, instruments, Ze, prospective fault
  current, earth electrode resistance, main bonding, insulating floors and walls, in
  IT systems the insulation monitoring device and the first fault current, next
  inspection), the visual inspection of 6.4.2 with own items, an overall verdict
  (*Passed*, *Not passed*, *Incomplete*, *Not tested*) and a signature that any later
  change takes away. Insulation is recorded L–PE, N–PE and L–N; the protective
  conductor is shown against its resistance calculated from the cables; the fault
  current measured at the origin is checked against the breaking capacities. Every
  limit is a setting of the report with its default and source, for the edition the
  installation is verified against. Entered in the editor's pane *Tools › Inspection
  and test report* (without a project server), in *Edit in table*, with the command
  `inspection_report` and **on a
  tablet or a phone** on the web page of the project server, where reviewers and
  editors save each card without opening the project and without a lock. The report
  exports as an Excel workbook ([#215](https://github.com/nilres/OpenECraft/issues/215)).
- **Website and public servers:** the website [openecraft.org](https://openecraft.org)
  with its live demos, the web editor at
  [editor.openecraft.org](https://editor.openecraft.org), a public parts server at
  [parts-server.openecraft.org](https://parts-server.openecraft.org) (the bundled
  manufacturer catalogs, readable without an account) and a public project server at
  [project-server.openecraft.org](https://project-server.openecraft.org) (with an
  account). The packages name the website as their homepage.
- **Pages of the website for comparing and for each kind of work:** OpenECraft beside
  EPLAN Electric P8, AutoCAD Electrical and QElectroTech (`/compare/`), and pages for
  panel builders, electricians and schools (`/panel-builders/`, `/electricians/`,
  `/education/`), readable without WebAssembly and in the languages of the website.
- **MCP server for agents:** it lists the about 50 tools for schematics (about 30 kB
  instead of 260 kB for all 446) and reaches the others through `find_tools`,
  `describe_tool` and `call_tool` (`OPENECRAFT_MCP_TOOLS=*` lists all of them as
  before). Relative paths are in `OPENECRAFT_MCP_ROOT`, also when a client such as
  Claude Desktop starts the server in a folder of its own; the instructions name the
  folder, and messages show Windows paths without `\\?\`. Cables: commands
  `add_cable`, `set_cable` (type, cores, cross-section, length, description) and
  `list_cables`; `add_cable_definition` creates the cable it names; a cable part with
  other core designations (`apply_cable_part`, also in the editor's *Cables* pane)
  moves the wires to the new cores instead of leaving "core 1 is not a core of the
  cable". Without a parts server `parts_search` and `parts_get` use the project and the
  built-in catalog, and `assign_part` names similar parts for an unknown number.
- **Contributing and AI agents:** a contributing guide, issue forms for bugs, features
  and parts, and a guide with a reproducible demo for using the MCP server with Claude
  Code, Claude Desktop, Cursor or VS Code ([AI agents](docs/launch/ai/README.md)); the
  store listing of the Linux packages has screenshots.
- **Legal notice, disclaimer and privacy notice in the editor and on the servers:**
  *Help › Legal and privacy* of the editor and *Legal and privacy* of the parts manager
  show the disclaimer of OpenECraft and a privacy notice (what the application stores
  and which servers it talks to); the web pages
  of the parts server and the project server have the links *Privacy* and *Legal
  notice* and the disclaimers below the page. The operator of a web editor or a server
  sets the legal notice (*Impressum*) and an addition to the privacy notice with the
  fields of the website: `legal` of the `config.js` of a web editor or a web parts manager, `[legal]` of a
  server's configuration file, or the variables `OPENECRAFT_LEGAL_…` of the Docker
  images ([web editor](docs/installation.md#legal-notice-of-a-web-editor),
  [parts server](docs/parts-server.md#legal-notice-disclaimer-and-privacy-notice),
  [project server](docs/project-server.md#legal-notice-disclaimer-and-privacy-notice)).
- **Smaller download of the web editor:** the Docker image of the web editor
  compressed the 61 MB WebAssembly anew for every visitor, quickly and therefore to
  24 MB. The build of the image now compresses it once and nginx sends that copy:
  12 MB with Brotli to browsers that ask for it (over HTTPS), 21 MB with gzip
  otherwise. The image of the website sends Brotli copies of its module and of its web
  editor as well. `worker.js` of the web editor, which has no hash in its name, is no
  longer cached for a year, so a new image is not run with the worker of the old one
  ([web editor](docs/installation.md#docker-image-of-the-web-editor)).
- **Faster start of the web editor:** the page shows the progress of its download
  instead of a text alone. It no longer carries the texts of all twenty languages:
  those of English, German, French and Spanish are built in, the file of another
  language is fetched when the language is used (`i18n/` beside the page). The
  settings of the editor are stored as JSON, which leaves the code for a second format
  out of the page; the desktop still reads the settings stored before, the web editor
  starts once with its default settings and an empty macro library (the open project
  and the parts database are kept). A release build of the page is optimised for size
  (cargo profile `web`), which makes a search of the 3D routing 7 % slower. Together
  the WebAssembly shrinks from 61 MB to 32 MB: 8 MB with Brotli, 12 MB with gzip.
  The web builds of the parts manager (28 MB to 23 MB) and of the website's module
  (40 MB to 28 MB) are optimised for size as well; the desktop programs stay
  optimised for speed.
- **Light theme on Linux:** with the theme *System* the editor and the parts manager
  started dark on Linux, where the window system does not report the desktop's theme.
  They now take the colour scheme of the desktop from the settings portal (GNOME, KDE
  and others, also in Flatpak and snap) or a dark GTK theme (`GTK_THEME`), follow a
  change of it while running and are light without either. A theme chosen in the
  settings stays as it is.
- **AppImage updates with AppImageUpdate:** the AppImage carries update information
  (`gh-releases-zsync`) and each release has its `.zsync` file, so AppImageUpdate,
  Gear Lever and similar tools update it from the latest release, downloading only the
  changed parts. The editor's own update keeps working.
- **Report a bug from the editor:** a *Report a bug* button at the right of the quick
  access row (also Help › Report a bug… and File › Help) opens a form for what
  happened, the steps and the expected result, with a screenshot of the window and
  the technical details (version, system, language, workspace, counts of the open
  project, the last messages; no project contents), all reviewable and editable.
  *Open GitHub issue form* opens a new issue on GitHub with the report filled in and
  copies it; nothing is sent from the editor. The screenshot is copied or saved as PNG
  to attach it there.
- **Logo in the editor:** the quick access row at the top of the editor (desktop and
  web) starts with the OpenECraft logo and name, as the website and the servers' web
  pages do; clicking them shows *About OpenECraft*. The web editor's browser tab shows
  the logo too.
- **Icons without stray lines:** the icons with an ellipse (Report a bug, language,
  cable, ellipse, database) drew a thin line through themselves and their
  surroundings, and the filled ones (select, star, theme) had faint spikes at their
  points. They are now drawn cleanly in the light and the dark theme.
- **Loading screen in the web editor:** opening a large project in the browser, such as
  example 11, froze the page for up to half a minute (Firefox reported the page as not
  responding). The web editor now shows the *Opening the project* screen, as the desktop
  app does, and searches the 3D routing of the cables, which took nearly all of that
  time, in a worker of the page (`worker.js`, a second instance of the module), so the
  page stays responsive meanwhile. So it does after an edit that changes the wiring
  and after a change of the language: the analysis follows at once, the routes once
  the worker found them, as on the desktop. The examples' routings come with the page
  (`routing/`, as on the website), so an example opens in about a second.
- **Website on phones and tablets:** the console section made the page several
  screens wide and the bar was cut off on a phone. The sections now fit the screen,
  the links of the bar are a menu on narrow screens, the demos follow the width of the
  screen and say how to use them with fingers, and buttons and list rows are larger
  on touch screens. With the browser's data saver the 40 MB module is loaded with the
  first tap, not while scrolling.
- **Website in all 20 languages:** the texts of the website were translated into
  English, German, French and Spanish only; the 16 further languages now have them
  too.
- **Compressed downloads behind a reverse proxy:** the website and web editor images
  sent the WebAssembly (40 MB instead of 15 MB for the website), the scripts and the
  style sheet uncompressed when a reverse proxy spoke HTTP/1.0 to them, as nginx's
  `proxy_pass` does by default. They now compress for HTTP/1.0 too and answer with
  `Vary: Accept-Encoding`, so that caches keep the compressed and plain files apart.

## [0.1.2] - 2026-11-15

- **Website with live demos:** `website/` is a page that presents the project and
  runs it: the schematic editor and the panel in 3D as canvases, the project check,
  the reports, a console with the commands of the command line and the exports, all
  on one example project in the browser, in the 20 languages of the editor. It is
  deployed as static files (`cd website && trunk build --release`) or with the Docker
  image `ghcr.io/nilres/openecraft-website`, which serves the web editor at `/editor/`
  as well ([website](docs/website.md)); where the links of the page lead (web editor,
  repository, downloads, documentation, issues) is set in `config.js` or with
  environment variables of the image (`OPENECRAFT_EDITOR_URL`, …). The 3D routing
  of the examples comes with the page; that of a changed project is searched in a
  worker, so the page stays usable meanwhile. The demos are the editor's own code: its
  shell tables, document state and drawing views moved into the library crates
  `openecraft-shell`, `openecraft-session` and `openecraft-canvas`.
- **Legal notice on the website:** the operator of a site sets a legal notice
  (*Impressum*: name, address, email, phone, representative, register entry, VAT ID,
  responsible person, further text) in `legal` of `config.js` or with the variables
  `OPENECRAFT_LEGAL_…` of the Docker image; the footer then links to it, labelled in
  the language of the page ([website](docs/website.md#legal-notice)). The image
  writes `config.js` with a start script, so any character is allowed in a setting.
- **Privacy notice, licenses and disclaimers on the website:** the footer links a
  privacy notice (what the page does: no cookies, no tracking, nothing sent; the
  operator adds the hosting and the server logs with `legal.privacy` /
  `OPENECRAFT_LEGAL_PRIVACY`) and the license files of OpenECraft, its fonts and its
  libraries, and says that OpenECraft is not affiliated with the owners of the
  product names it mentions and comes without warranty. The page has a Content
  Security Policy that keeps it to its own address, the Docker image sends
  `Referrer-Policy` and `X-Frame-Options`
  ([website](docs/website.md#privacy-notice-licenses-and-disclaimers)). The image
  sends the WebAssembly compressed by its build instead of compressing it for every
  visitor, and the page has an icon for the home screen of iPhones.
- **Website shown before its demos are loaded, and in every language for search
  engines:** the page shows a picture of the first sheet and loads the 40 MB module
  afterwards (at the first scroll, click or key, or when the browser has time). The
  build writes the page in every language beside the English one (`de.html`, …) with
  translated title and description; with the public address the pages name each
  other (`hreflang`) and the sitemap lists them. The image logs visits without whole
  IP addresses, and links to the page are previewed with the name and a screenshot
  ([website](docs/website.md#search-engines-and-link-previews)).
- **Website for search engines and link previews:** the page has Open Graph and
  Twitter card tags, structured data (`SoftwareApplication`), a translated title,
  texts for the pictures of the gallery, which are WebP files of a fourteenth of the
  size of the screenshots, and headings in order. With its public address
  (`OPENECRAFT_SITE_URL` of the Docker image, or `installer/docker/website-site.sh`
  on a page deployed by hand) it gets a canonical address, a preview image for links,
  a sitemap and a robots.txt naming it
  ([website](docs/website.md#search-engines-and-link-previews)).
- **Automatic saving of shared projects**: a project opened from the project server
  is saved to it by itself, 30 seconds after a change and every 30 seconds while the
  work goes on (*Settings › Servers* or the *Project server* pane: on / off, 10 to
  600 s). Unfinished drags and text inputs are not sent, saves run one at a time and
  release no locks; `Ctrl+S` still saves at once. The status bar and the pane show
  *Saved*, *Not saved yet*, *Saving…*, *Waiting for the server*, *Save failed* and
  *Partly saved* apart, with the time of the last save the server confirmed. During
  an outage the changes wait, the local recovery copy is written at once (and named
  only once it is written) and the save follows when the session goes on
  ([project server](docs/project-server.md)).
- **Properties and copies of server projects** (#186): the project list of the
  *Project server* pane selects a project; *Properties…* shows its properties as
  saved on the server and changes them without opening the project (for who may
  change the project data, while nobody has locked it; only the properties are
  written, never the whole project). *Copy project…* shows the properties of the copy
  at once: a free name on the server and the title, description, company, author,
  date, revision and project properties of the original to adjust; *Create and open*
  creates the copy from the saved state and opens it, *Cancel* leaves nothing on the
  server. The original, its sessions, locks and access rights stay untouched; the
  copy belongs to who created it and starts without the original's review records,
  released revisions and baselines unless asked for. Unsaved changes of the open
  project are asked about first; a project changed on the server meanwhile is
  reported before the copy is made. The server records the project and revision a copy
  was made from. Needs the updated project server.
- **View cube in the 3D views**: the 3D view of the panel layout shows a view cube
  in its top right corner and an axis triad (x red, y green, z blue) bottom left. A
  click on a face, edge or corner of the cube turns the camera to look from there
  (26 views, the corners isometric), a drag on it orbits; its buttons turn the view
  by 90°, go back to the starting view or show everything. It replaces the buttons
  of the standard views. The 3D previews of parts (part editor, data portal,
  installation) have a small cube without labels and glide to the view clicked.
- **Who created and last changed a shared project**: the project list of the
  *Project server* pane and of the server's web page shows *Created by*, *Last
  changed by* and *Last changed* for each project (`created_by`, `created_at`,
  `changed_by`, `changed_at` of `GET /api/v1/projects`). The project server records
  the signed-in user of the creation and of every save that changes the project;
  opening, keeping a session alive and saving unchanged content do not count.
  Projects of earlier versions show *Unknown* until their next change.
- **Docker image of the web editor:** `ghcr.io/nilres/openecraft-web` serves the
  web editor with nginx on port 8080, built by `installer/docker/Dockerfile`
  (target `editor-web`) and published with the server images;
  `installer/docker/compose.yaml` starts it with both servers
  ([installation](docs/installation.md#docker-image-of-the-web-editor)).
- **Web page of the project server**: started with `--web` (or
  `OPENECRAFT_PROJECT_WEB=true`, `web = true` in its configuration file), the project
  server serves a web page with the projects the user may see and a read-only view of
  each: the pages by section or by structure, the devices with their places and the
  pages drawn as on paper, with the locks of the users working on them. Project
  managers edit the permissions of their projects; administrators get an
  administration area for the users, the access rights (access without sign-in,
  roles, grants) and the directories (Active Directory, LDAP, with a test), and a
  view of the open sessions (user, project, saves, locked pages) with the history of
  the ended ones, which the server keeps in `sessions.jsonl` of its data directory. The
  server also offers the directories over its API (`/api/v1/directories`) and tells
  the caller's user and rights in `/api/v1/info`. The page shares its sign-in, access
  administration and styles with the parts server's data portal (new crate
  `openecraft-web`), and its project views with the editor's navigator (new crate
  `openecraft-view`).
- **Shared projects recover expired sessions** (#183): the editor tells a server
  that does not answer, an ended project session (expired, or the server restarted)
  and an invalid sign-in apart. An ended session opens the project again with the
  existing sign-in, without asking for the password; your unsaved changes are put
  onto the server's current project and lock again, while changes another user
  made meanwhile (or pages they removed) win and your version is kept in
  *Project server › Kept changes*. After an invalid sign-in, signing in again in the
  Project server pane continues the project. A failed save now shows the lost
  connection at once; the pane and the status bar show the connection apart from
  whether your changes are saved on the server, and a restored connection clears the
  old connection error but not an unsaved failed save. *Keep working on a local
  copy* ends the shared session and keeps the project with your changes locally.
- **Freestanding PV arrays:** ground-mounted PV arrays on the plot, added in the
  Buildings pane (*Freestanding PV arrays*) or clicked into the site plan: rows of
  tilted tables with modules on top of each other, on rails over table beams on rammed
  posts (generic `GEN.PV-POST-RAM` and `GEN.PV-TABLE-BEAM`), free of shade in winter.
  Their modules and mounting go into the bill of materials, they have strings like the
  arrays on the roofs, their leads run through a cable trench to the devices, and the
  site plan and the 3D view draw them. Checked for arrays on each other, on a room and
  outside the plot boundary. Commands `add_pv_array` / `set_pv_array` without building
  and roof, with `stack` and `clearance`
  ([panel layout](docs/features/panel-layout.md#buildings-levels-and-shafts)).
- **Roofs picked in 3D:** a click on a roof in the 3D view shows it in the Layout
  properties, where a PV array or a roof window is added at the point clicked. The
  PV array window adds a string to the array with *+ String* beside its strings.
- **Shared saves one at a time** (#182): a save to the project server waits for
  the answer to the one before it (Save or Ctrl+S again sends the project as it is
  then), and an answer marks only what its request sent as saved: edits or Undo
  made while saving stay unsaved. Save and release keeps a page edited again
  while saving and requests its lock again. Answers that arrive out of order no
  longer take the project back to an older revision, a failed save sends and
  releases nothing more, and closing or replacing a shared project ends its
  session only after the save under way. The live project server tests run with
  `scripts/test-project-server-live.ps1` (formerly `test-cable-rename.ps1`).
- **Keep me signed in** (#184): optional project-server sign-in persistence on
  Windows using Credential Manager, separately for each server and account. The
  editor validates the saved session and reads current account rights before
  using it. Sign out preserves open work as a local recovery copy, removes the
  remembered credential and ends the account session after pending project closes.
  Change user keeps the remembered sign-in for switching back. Reauthentication
  retains pending save confirmations; stale windows cannot delete newer tokens.
  Browser, macOS and
  Linux sign-ins remain in memory only; remembering does not extend server expiry.
  Remembered sign-in requires the updated project server; older servers still
  support manual sign-in.
- **Shared saves keep conflicting local edits** (#181): when the project server
  leaves changes out of a save (locked or changed by another user), when a lock
  is refused or lost, or when another user changed a target first, the editor
  keeps your version before it shows the server's. *Project server › Kept changes*
  lists these copies to compare with the open project, take over again as an
  undoable edit (not while another user holds the lock), export as a project file
  or discard; they are stored and survive closing the app or reopening the
  project. A partial save is reported as such and never marks the project as
  saved; the unsaved-changes question mentions the kept copies. Changes still
  waiting for their lock are no longer replaced by a refresh.
- **Cable core labels** (#172): automatic text clearance from definition lines,
  wires, nearby symbols and labels; direct text dragging without selecting the
  wire first, with a hover target. Align the crossed core labels of a definition
  with a page preview, common side and clearance. Applying replaces only those
  label positions in one undo step; manual offsets retain their original meaning.
  Unresolved placement conflicts are outlined in the editor and block alignment.
  The same positions are used by screen, SVG and PDF, and by the registered
  `preview_core_labels` / `align_core_labels` commands.
  **Rendering change for existing projects:** automatic labels without manual
  offsets use the new layout, including on released pages and in PDF/SVG exports.
  Release protection prevents edits; it does not select the previous renderer.
  Saved manual offsets retain their positions. Page drawing reuses the caller's
  index and the editor shares one label layout for drawing and pointer targets.
- **Quick cable rename** (#174): select a cable definition or its label and use
  *Rename cable…* in the context menu, the properties or the cable navigator.
  The dialog selects the complete tag, validates it before applying and updates
  references across pages in one undo step. Shared projects acquire all affected
  locks first. Also available as the `rename_cable` CLI/MCP/plugin command.
  Canvas context menus stay open during a left-button press so their commands
  actually run on release.
  Session-bound snapshots keep own locks identifiable when loading concurrent
  page changes. Older servers use their GET snapshot and an authenticated status
  at the same revision, preserving own locks without guessing from user names.
  Cancelling an in-flight rename releases its new locks after the request has
  finished; existing locks and locks protecting other local edits are kept.
- **Cable core assignment** (#173): preview crossed wires, free cores and the
  assignment order from the line start. Insufficient cores or conflicting wire
  assignments leave all pending assignments unchanged and show a persistent
  check warning. Correct the cable/core list before assigning again. Existing
  assignments and cores used on other pages are preserved. CLI/MCP can inspect
  `preview_cable_definition` and explicitly `apply_cable_definition`.
  Rejected new definitions do not create unused cables. Imported core names
  without a cable are preserved as conflicts; disabled assignment buttons explain
  the reason. Interactive previews reuse the session index.
- **PV arrays in 3D:** a click on an array opens its properties (modules and their
  data, peak power, mounting and material, earthing, strings with their values and the
  lengths of their leads, problems, and its settings). The cabling of the strings is
  drawn from module to module and down to the generator junction box (`combiner`) with
  the DC main cable on to the inverter: every module's plus lead (red) meets the next
  module's minus lead (black) at a connector; *Show › See-through PV modules* shows it
  under the modules. The mounting gets roof hooks
  and an earthing point with its clamp on each rail or row of mounting bases, bonded by
  the earthing conductor to an earthing busbar (`set_pv_array` `earthing`). *Show ›
  Hide PV modules* shows the mounting. A room under the roof shown alone shows the
  arrays and the roof windows over it; roof windows are no longer covered by the roof
  seen through from outside. Example 16 places the inverter and the bonding busbar in
  the attic ([panel layout](docs/features/panel-layout.md#buildings-levels-and-shafts)).
- **Earthing and lightning protection:** buildings get earth electrodes (foundation
  earth electrode in meshes, ring earth electrode, earth rods; connected to a main
  earthing busbar) and a lightning protection system of class I - IV (air-termination
  conductors on ridges and hips or as a mesh on flat roofs, air-termination rods, down
  conductors with test joints into the electrodes), added in *Site › Earthing and
  lightning protection* (rods clicked into the site plan), with their material,
  diameter and mounting hardware (conductor holders, rod holders or concrete bases),
  selected by a click in 3D or the site plan and set in their properties, drawn in 3D and in the site plan,
  their material in the bill of materials, checked (down conductors per class, PV
  arrays in the protection angle). Commands: `add_earth_electrode`,
  `set_earth_electrode`, `set_lightning_protection`, `add_air_rod`, `set_air_rod`
  ([panel layout](docs/features/panel-layout.md#buildings-levels-and-shafts)).
- **Moving buildings:** *Site › Move buildings* is an edit mode of the site plan in which
  buildings are dragged to their places and turned by 90°, with the rooms standing in
  them.
- **Outlets, switches and heating:** the menu has tabs, a search, filters by maker and
  type and a 3D preview of the part picked; outlets and switches are drawn with their
  models in the 3D view (frames, sockets with earthing clips, tilted rockers).
- **Split projects for version control.** A project can be stored as
  a folder of small files instead of one `.oec` file: the index `<name>.oecp`, one file
  per page, one per device, part, cable and other record of the project-wide data, and
  the embedded documents and images as plain files named by their hash. Every JSON
  file is one line and depends only on the content, so a change touches only the files
  it concerns and two people editing different pages do not conflict. `convert_project
  --format oec|oecp|oecz` converts between the project file, the split project and the
  archive; `--project <name>.oecp`, `open_project`, `save_project`, templates,
  subprojects, the project index and batch changes read and write split projects. In
  the desktop editor *File › Save as split project…* writes one (into a folder of its
  own when the chosen folder holds other files), *Open*, the recent files, templates,
  the comparison, subprojects and the project database read them, *Save* rewrites only
  the changed files, and the installers open `.oecp` files with the editor. The web
  version cannot open folders and keeps `.oec` and `.oecz`. **Archives (`.oecz`) are
  written in version 2**: they hold the files of a split project instead of one
  `project.oec`, so an embedded file used several times is stored once; the manifest
  names the version (`version`), archives of version 1 are still read, and versions
  of OpenECraft before this one cannot read the new archives. The **project server
  stores its projects as split projects** (`<name>/<name>.oecp` in the data
  directory) and writes only the files a save changed; project files of earlier
  versions are converted at the first start and kept as `<name>.oec.bak`. For **git**,
  saving writes a `.gitattributes` that keeps the files unconverted, and the merge
  driver `merge_project_file` merges the JSON files record by record (fields of a
  record, records by their id, the order of pages and records, the id counter);
  `check_project_data --repair` renumbers ids two branches gave twice
  (`docs/command-line.md`). Copies of a split project start the ids of their new
  objects at different random places, so that this is rare. A save writes only the
  files this side changed: what another program changed in the folder meanwhile (a
  `git pull`) is kept and read in, and a file changed by both is not overwritten.
  A file git merged as text is named when the project is opened. Large split
  projects stay fast: the records of a kind are spread over 16 folders, a save
  writes only the pages and data that changed, the folder is read once on all
  threads, and a save is one step that a crash either leaves undone or the next
  access finishes (journal `.oecp-save`). The `.oec` file stays the default (#149).
- **Parts server: groups, catalog permissions, directories and a dashboard.** Users
  are gathered in **groups** of the server (*Administration › Groups*, `/api/v1/groups`;
  the groups of local accounts become such groups at startup), and grants to a group
  apply to its members, local or from a directory. Each catalog gets **permissions**
  of users and groups (*Catalogs › Permissions*, grants on `catalog:<id>`), which
  apply to the catalog and its parts whatever their manufacturer. Users who may change
  parts create them on the web page (*New part*) and edit or delete those they may
  change. The **Active Directory / LDAP** connections are set up and tested in
  *Administration › Directories*. A **dashboard** shows graphs of the parts (per
  manufacturer, group, catalog, lifecycle, changes per month, completeness);
  administrators hide it on the web page, with `--dashboard false`,
  `OPENECRAFT_DASHBOARD` or `dashboard` in the configuration file. **Exports carry the
  version of the server** (`export` in `export.json`, which is now an object with
  `parts`, a first line in `export.csv`, the `meta` table of backups, the header
  `X-OpenECraft-Server-Version`). The web page shows the OpenECraft logo, its title
  leads back to the start page and the list shows 10 to 200 parts per page.
  **Catalogs have company logos** (*Administration › Catalogs › Edit*,
  `/api/v1/catalogs/{id}/logo`), shown on the catalog cards and on their parts; the
  bundled catalogs bring the manufacturers' logos (from Wikimedia Commons, name badges
  for COSMO, Janitza, MDT and Pylontech). The editor's *Data portal* shows the logo of a
  part's catalog and the parts manager the logos of its catalogs, where they are also
  changed or removed; *Settings › Appearance › Data portal* (editor) and *Logos* (parts
  manager) hide them ([parts server](docs/parts-server.md), [access control](docs/access-control.md)).
- **Enclosure packages of configurators** (#176): *Import parts* (editor, Parts
  Manager, `parts_import`) reads the ZIP archive of the Rittal configurator: the parts
  of its bill of materials, the configured enclosure with size, GTIN, configuration id,
  the preview of its EPLAN macro as picture, the bodies of the EPLAN Pro Panel macro
  (or else the STEP model) as 3D model, the place of its mounting plate (part data
  `Mounting origin`, used by new enclosures of the part) and its restricted areas, and
  the macro, EPLAN project, STEP file and PDFs as attachments
  ([parts](docs/features/parts.md)). **Restricted areas** of enclosure parts (mounting
  data, on the faces of the enclosure) are drawn hatched in the panel layout, which
  reports devices in a placing area and cutouts and holes in a cut-out area
  ([panel layout](docs/features/panel-layout.md#restricted-areas)), shown in the 3D view
  and edited in a table of the part editor. An enclosure of a maker's part that names
  its system keeps that part instead of the catalog's body (also in the bill of
  materials), and the **3D view and 3D exports show the maker's model** of the
  enclosure. Mounting plates that are not centred get their size (`Mounting size`,
  `mounting_size`). Importing a part again refreshes the project's copy with what the
  import brings (models, mounting data, technical data). Unpacked EDZ files and vendor
  folders take 3D models from their 3D macros, and macros with bodies in a form not
  read are reported. The 3D macros of EDZ files give their parts a 3D
  model. *Import parts* tells its result in a box at the bottom right. Cabinet doors
  can be hinged on the right (*Door hinge*, `door_hinge`, part data `Door hinge`; the
  Rittal import finds it from the hinge blocks): the door view, the 3D view and the
  door wiring follow it. STEP files whose arcs are given by their vertices
  only (as Open CASCADE writes them) are read now, and a body STEP cannot convert no
  longer fails the whole model.
- **Logos in title blocks** (#165): title blocks and drawn report forms get image
  elements (*➕ Image*), with a picture of their own (e.g. the company logo, kept in the
  title block and its file) or the new project logo of *Project properties › Logo*
  (e.g. the customer's), fitted with its aspect ratio; the cover page shows the project
  logo above the project name or at a place and size of its own (`set_cover_logo`). Texts of forms can be bold, italic and rotated, and new placeholders show the
  previous and next page (`{page.previous}`, `{page.next}`) and revision tables
  (`{rev.1.name}`, `{rev.2.date}` …). Commands: `list_title_blocks`, `set_title_block`,
  `delete_title_block`, `set_default_title_block`, `set_page` (`title_block`),
  `add_title_block_image`, `set_project_info` (`logo`)
  ([reports and checks](docs/features/reports-and-checks.md#forms)).
- **Customised forms and drawings:** elements of title blocks and drawn forms can be
  limited to page types or to a filled placeholder (revision tables), get their own
  colour and dashes, and QR codes encode texts with placeholders. Title blocks follow
  the page type and the plot frame (*Title block by page type*, frame property). A
  **stamp** across every page follows the revision workflow (DRAFT, FOR APPROVAL,
  nothing or AS BUILT when released) and `{rev.status}`, `{rev.approved_by}`,
  `{rev.approved_date}` show who approved. Report forms get total rows, shaded rows
  and column alignment. The **company library** on the parts server shares title
  blocks, report schemes and plot frames between projects (`GET` / `PUT
  /api/v1/libraries/forms`). Commands: `set_stamp`, `set_default_title_block`
  (`page_type`), `set_frame` (`title_block`), `parts_company_forms`
  (`publish`)
  ([reports and checks](docs/features/reports-and-checks.md#forms)).
- **More data from EDZ files** (#162): connection points keep the wires their clamps
  take (smallest and largest cross-section, most wires), and the new check *Wires at
  connection points* warns about more wires than that or wires too thin or too thick.
  Drilling patterns tell tapped from through holes and give the cutout of a part (an
  HMI panel's `197 x 141` instead of a Ø141 hole); EPLAN's rail data or a text naming
  the rail make a part one for a mounting rail of that size. The product picture is
  kept with the part and shown in the part details with its mounting and wiring data,
  and the part XML of an unpacked EDZ file is read with its connection points, drilling
  pattern, macros and picture ([parts](docs/features/parts.md)).
- **Placed cutouts** (#162): a part has any number of cutouts and door cutouts, each with
  its centre, turn and corner radius (table and preview in the *Mounting* tab of the part
  editor, text `197 x 141 @ 0/-6.5 R3 15°`, read from EDZ drilling patterns). The
  openings sit there and turn with the device, the NC data carry turn and radius, and
  the manufacturing check reports cutouts beyond the device front or in the free edge
  of the door and the walls ([panel layout](docs/features/panel-layout.md)).
- **Scaled symbols** (#162): *Scale* in the properties of a placed library symbol (or
  `update_symbol` with `scale`) draws an imported symbol larger or smaller, its texts
  at their size and its wires following ([symbols](docs/features/symbols.md)).
- **Administration of the parts server on its web page:** *Administration* shows an
  overview of the server and manages the users (create, change, delete, last sign-in,
  sign out everywhere), the access rights (sign-in for reading, roles, grants), the
  catalogs (also installing the bundled ones), the import of parts, and exports and
  backups: the parts as CSV or JSON, catalogs, users, access settings (also restored)
  and the whole database as one SQLite file. On a new server an administrator signs in
  with the access token. New API: `GET /export.json`, `GET /backup`, `GET /bundled`,
  `POST /bundled/{id}`, `DELETE /users/{name}/sessions`; `GET /users` also returns the
  open sessions and the last sign-in ([parts server](docs/parts-server.md)).
- **Registration on the parts server:** users can create an account themselves
  (*Register* next to the sign-in) and become readers, when it is switched on in
  *Administration › Access rights* or with `--registration`, `OPENECRAFT_REGISTRATION`
  or `registration` in the configuration file; it is closed by default. New accounts
  wait for the approval of an administrator (*Administration › Users*: approve or
  reject) unless approval is switched off. Registrations are throttled per client,
  names that grants refer to cannot be taken. Command line / MCP:
  `parts_registration` (`enabled`, `approval`), `parts_user_approve`. New API:
  `POST /register`, `GET|PUT /registration`, `POST /users/{name}/approval`; `/info`
  tells whether the registration is open.
- **EPLAN Data Portal downloads:** DXF and commercial-data downloads use the current
  POST API, and the connection test checks the protected file-provider service without
  downloading commercial data. On Windows, an explicit Remember token option lets
  a verified PAT be shared securely between the editor and CLI/MCP through
  Credential Manager ([parts server](docs/parts-server.md#shared-data-portal-pat-on-windows)). The first
  GUI request loads the saved PAT in the background automatically, without requiring
  a connection test. Concurrent requests share the lookup.
- **Straight ferrules and terminals:** a wire or cable core with a ferrule or a crimped
  terminal runs straight out of its connection point for the length of it (with its
  collar or insulated sleeve) and bends only behind it, in the 3D routing and in the 3D
  view, instead of bending the ferrule where it goes into the device
  ([panel layout](docs/features/panel-layout.md)).
- **Keys and gestures:** *File › Settings › Keys and gestures* configures every key,
  modifier and gesture in one place: the keyboard shortcuts (now also the keys that
  move through the 3D view, and the panel layout follows the keys of Rotate, Delete and
  Fit), the modifier keys (adding to the selection, opening links, a single item of an
  assembly, *Keep connections* reversed for a move, rotating back, moving faster in 3D,
  the wheel turned sideways or zooming),
  the mouse buttons that pan, orbit, cancel, rotate while moving and the double-clicks,
  and what the wheel does, two fingers (pan and zoom together, zoom only or pan only)
  and three fingers on a touch screen. It replaces the *Navigation* and
  *Keyboard shortcuts* settings ([user interface](docs/user-interface.md)).
- **Moved wires stay connected** (#133): a wire moved on its own no longer leaves the
  connection points it ends at; it gets a new leg from the point, or slides along the
  rail it ends on. *Edit › Keep connections* (on by default) switches this and the
  stretching of attached wires off, so the selection moves alone; Alt held at the
  start of a drag reverses it for that drag. Dragging the square handle at an end of a
  selected wire moves only that end, to disconnect it or connect it elsewhere. Commands:
  `move_items` (`keep_connections`), `move_wire_end`
  ([schematic](docs/features/schematic.md#editing)).
- **Server administrator from the environment:** `OPENECRAFT_ADMIN_USER` (parts server)
  and `OPENECRAFT_PROJECT_ADMIN_USER` (project server) name the administrator account
  created at startup, as `--admin-user` does, so a Docker container gets its first user
  from environment variables alone ([installation](docs/installation.md#docker-images-of-the-servers)).
- **Full-canvas schematic crosshair:** *File › Settings › Appearance* can extend the
  placement crosshair to the edges of the schematic canvas, following the snapped
  working point.
- **AppImage on more systems:** the AppImage carries the keyboard and cursor libraries
  of X11 (xkbcommon, Xcursor, Xi), so the editor and the parts manager start on systems
  without them instead of quitting with *Library libxkbcommon-x11.so could not be
  loaded*.
- **Invisible grid lines:** connection points and wire ends off the drawing grid, as in
  imported drawings or on device boxes of any size, add invisible grid lines through
  them. The pointer snaps to them where they are nearer than the grid, so wires can be
  drawn from such points and things connected to such wires. A symbol being placed or
  moved snaps from its own connection points, so they land on such lines and
  auto-connect joins them ([schematic](docs/features/schematic.md)).
- **Auto-connect hints:** while a symbol is placed or moved with the mouse, faint
  dotted lines show the wires auto-connect would draw
  ([schematic](docs/features/schematic.md#routing)).
- **Cut, copy and paste in the panel layout** (#153): right click an item in the front
  view for *Cut*, *Copy*, *Paste*, *Properties* and *Remove* (devices go back to the
  devices to place), or use `Ctrl+X` / `Ctrl+C` / `Ctrl+V`. Rails, ducts and the other
  items are copied with what is mounted on them, without devices; cut devices go back
  to the devices to place. The copy follows the pointer until a click places it
  ([panel layout](docs/features/panel-layout.md#enclosures-and-devices)). New command
  `copy_panel_items`.
- **Profile sizes on mounting layouts** (#152): cable ducts, mounting rails and busbar
  systems are labelled with their cross-section and cut length
  (*60 × 100 mm, L = 940 mm*) on mounting layout pages and in the panel layout, on the
  longest stretch no device covers (only the length where the whole label does not
  fit), beside the end of a full one. The panel legend lists them after the devices with part number, cross-section
  (width × height) and cut length; the bill of materials lists the pieces to cut below
  each of their parts (*2 pcs, Cut length 550 mm, +CAB1*).
- **Panel layout profile sizing** (#135): select a mounting rail or cable duct and drag
  either end to change its length while the opposite end stays put.
- **Connection symbols** (#96): Auto-connect wires the branch of a T-junction that sits
  on one continuous wire, as it does on a wire split at the junction. While a connection
  symbol tool is active, Tab (*Next routing of the connection symbol to place*) cycles
  the routing or orientation of the next symbol, Rotate turns it, and the Properties
  pane shows its routings to pick from; a placed symbol is no longer selected, so these
  changes never alter it; the tools show the Properties pane again when it was closed.
  A T-junction placed where three wires meet keeps the chosen routing. Connection
  symbols follow their wires when wires or devices move, also in fast drags, sliding
  along the rail with their drop, and wires branching off a moved wire stretch with it.
- **Trackpads and touch screens** (#134): every 2D and 3D view (schematic, front,
  floor and site plan, 3D view, field plan, symbol editor) zooms with a pinch and pans
  with two fingers, both in one movement; on a touch screen the first finger no longer
  selects, moves or orbits while two are down. The horizontal mouse wheel and
  `Shift`+wheel pan sideways. *Settings › Keys and gestures › Wheel and touch* chooses what scrolling does:
  *Automatic* (trackpads pan, mouse wheels zoom, told apart on macOS), *Zooms (mouse
  wheel)* or *Pans (trackpad)*, and can invert the direction of panning by scrolling.
  The symbol editor's canvas pans too (also with the middle mouse button).
- **Settings after an update check:** checking for updates no longer collapses Settings
  into an unusable title bar. Dialogs already stuck this way recover their contents.
- **Wire jumps** (#132): wires that cross without a connection can jump over each other
  with an arc, a square bridge or a gap, besides the plain crossing of before; the
  vertical or the horizontal wire jumps. T-connections show a dot, a large dot or no
  dot (a plain T); connections of four or more wires always keep their dot. Set in
  *Connections › Wire crossings…* (Settings › Wire crossings) with a preview, saved
  with the project and in settings schemes, drawn alike on screen and in PDF, SVG and
  DXF. Command `wire_settings`.
- **Rerouting moved connections** (#132, off by default): with *Route the connections
  of moved items anew* a wire left diagonal by a move is routed again together with
  the corners after it, up to the next connection point, junction or branch: the
  way of the least weight, its length in grid steps plus 1.2 per bend and 1.5 per
  wire crossed. Labels and connection definition points come along; without a way the
  wire is squared as before.
- **Startup and the source of the project** (#129): *File › Settings › On startup*
  chooses what opens when the editor starts: the start page with the local files and
  the projects of the project server (*Show project manager*), the last project from
  where it came – a server project is opened on the project server again, asking for a
  sign-in if needed (*Reopen last project*, the default), the project list of the
  project server without the last project (*Open project server*) or always the same
  local file or server project. A project file opened from the file manager still
  opens instead. The status bar always says where the project is saved: *Local file:
  …*, *Project server: … / Project: …* (with *connection lost* while the server does
  not answer) or *Local recovery copy of server project: …* – a project restored from
  the last session or closed on the server is never shown as the shared project, and
  the tooltip of *Save* names the destination. If the project server of the start is
  not available, a dialog offers *Retry connection*, *Sign in…*, *Choose another
  project* and *Open local recovery copy*; unsaved changes of the copy are saved or
  discarded on purpose before the shared project replaces them.
- **EDZ parts without a usable macro** (#131): a part whose first function is a
  generic one (the connection points of a drive or an HMI) is placed as a black box
  with room for its connection points instead of an earth electrode. Elliptic arcs of
  EPLAN macros keep the ratio of their axes and start and end where the macro says (the
  S7-1200 CPU 6ES7212-1HG50-0XB0 had a half circle of 400 mm across the page), and
  texts keep their justification (table labels stood on their lines, right-aligned
  texts ran into their neighbours). Open polylines of EPLAN macros stay open (each edge
  of the CPU was closed back to its start), and the schematic no longer draws spikes
  where a line turns back on itself. The part selection of *Add part…* no longer grows
  to the height of the screen.
- **Wire ends in 3D:** the 3D view of the panel layout shows the end of each wire and
  cable core at its connection point: the ferrule (metal sleeve and collar in its
  DIN 46228-4 colour) where *Wire ends with ferrules* is set, otherwise the bare copper
  conductor as long as it is stripped.
- **Terminations per wire end:** each end of a wire or cable core gets its own
  termination: bare conductor, ferrule, twin ferrule, ring, fork or pin terminal, flat
  plug or flat receptacle (insulated in red, blue or yellow by the cross-section,
  uninsulated tubular cable lugs from 10 mm²). It is chosen in the properties of a
  wire (*Wire ends*) or a cable (*Cable ends*, for all cores at one device), or with
  the command `set_termination` for a connection point, a device or one wire;
  `terminations` lists them. Ends without one keep the ferrule setting of the layout.
  The 3D view draws every termination (rings round the connection point, flat plugs,
  forks, pins and insulated sleeves in their colour, each cable core with its own
  cross-section); the production wire list shows the termination and parts of both
  ends, and the wiring assistant, the machine exports, the harness data and the bill of
  materials (with the new catalog parts) take them too.
- **Twin ferrules for two wires:** a twin ferrule belongs to the two wires ending at
  one connection point. Chosen for one of them it is chosen for the other one too
  (offered only where exactly two wires end), it is shown once in 3D, counted once in
  the bill of materials, named with the other wire in the production wire list and the
  wiring assistant (which puts the two wires one after the other, to be crimped
  together) and carried by the first of them in the machine exports (new fields *Twin
  ferrule with (from)* / *(to)*). Two cross-sections get the ferrule for the larger
  one. The check *Twin ferrules* warns about one with a single wire, at a point with
  more than two wires or for two cross-sections. New layout setting *Twin ferrules where
  two wires share a connection point* (command `set_ferrules`).
- **Workspaces show their view again:** a workspace chosen in the title bar shows its
  main view (the panel layout, the workbench, …) even where the page was left in front
  of it, and the commands of the layout view (3D view, floor plan, mounting plate,
  tools, …) bring it to the front instead of changing it unseen behind the page.
- **Rotate while moving a selection:** right-click during a drag to rotate its electrical
  components 90° clockwise; `Shift`+right-click turns them counter-clockwise. The
  selection stays attached to the pointer, in both schematic editing and panel layout.
- **3D routing keeps a route apart from itself:** a cable, wire or pipe whose ends lie
  too close for its bend radius no longer runs back across or alongside its own way
  (the supply cable `=GRID-W1` of the example `building_services` crossed itself below
  the house connection box); it takes a loop that keeps its thickness from itself, its
  bends and the nozzle it comes out of, and is reported as not routable where there is
  none. Cables and pipes through one wall penetration pass it side by side instead of
  through one point. The example `building_services` has its cable entry lower in the
  wall, the water service sleeve in front of its building entry and the couplings of
  the compressed air outlets beside their units, so that every line has room for its
  bends.
- **One cable per cable gland:** a cable gland takes one cable (the free one whose
  clamping range fits, nearest to where the cable heads); a cable that finds every
  gland of its cabinet taken is not routed and reported as an error that names the
  cabinet, instead of being drawn through a gland with another cable. Cable entry
  flanges still take several cables side by side. Cable glands are drawn with a model
  of their own in the colour of their material: outside the hexagon body, neck and
  dome on the outer surface of their wall (they floated a centimetre above it), inside
  the locknut and the end of the thread, which other routes keep clear of; and the
  generic catalog gains them in brass nickel-plated (`GEN.GLAND-M16-MS` …
  `-M63-MS`), as EMC glands with a contact spring for the shield braid
  (`GEN.GLAND-M16-EMC` … `-M40-EMC`) and two LAPP SKINTOP glands (ST-M and MS-M
  20x1.5) as manufacturer parts. The example `building_services` has a gland for every
  cable, sized to it, and the conveyor (`conveyor`, `engineering_workflow`) one for its
  motor cable, which came in through the middle of the bottom.
- **Connection point designations** (#116): each designation of a selected symbol can
  be dragged on its own, put left, right, above or below its connection point or reset
  to automatic placement (Properties › *Property placement*); the placement is stored
  with the symbol and turns and mirrors with it, without changing the connection point.
  Placed automatically, a designation follows the lead of its connection point and
  moves along it, to the other side or out beside the wire to keep clear of the
  symbol's graphics, wires, nearby symbols and its other texts (the surge protective
  device's PE no longer runs into its arrow). Command `place_pin_label`.
- **Interruption points:** the name and the cross reference no longer crowd the arrow:
  horizontal points show the name above and the cross reference below the conductor,
  inside the page, vertical ones beside the arrow. Both can be put above, below, left
  or right of the arrow for
  all selected points at once, or dragged on their own without moving the symbol, and
  reset to the automatic placement; the places are saved and exported, the cross
  reference keeps its link. Command `place_interruption_texts`
  ([schematic](docs/features/schematic.md)).
- CAD drawing imports return original geometry bounds and their page origin, so
  external importers can recover drawing coordinates without changing page placement.
- **Device boxes with device connection points:** a dashed box of any size drawn on
  the schematic is a device of its own (power supply, measuring instrument, control
  module) without a library symbol; device connection points placed on its outline
  belong to its device, lead away from its edge and are numbered on. Each point is a
  separate connection (`-A1:L`, `-A1:+24V`) in the connection reports; designations,
  directions, the box of a point and the place and alignment of its designation are
  editable, resizing a box takes the points on a moved edge and their wires along, and
  moving, copying, deleting and macros take a box with its points. Commands
  `add_device_box`, `update_device_box`, `add_device_connections`,
  `update_device_connection`, `list_device_boxes`
  ([schematic](docs/features/schematic.md)).
- **Device box roles:** a device box with the tag of a device placed elsewhere can add
  connection points to it (*Extension*) or show only selected connection points of it
  on another page (*Pin view*). Wires at a view belong to the point it shows, reports
  list that connection once, and neither role counts as a second main function. Role
  on `add_device_box` and `update_device_box`, command `show_device_pins`
  ([schematic](docs/features/schematic.md)).
- **Cable cores at the cable definition line:** the stroke, core designation and cable
  tag of each core sit where a cable definition line of its cable crosses the wire, so
  they line up on wires of different lengths (30 % of the wire without a line). The core
  designation and the cable tag of a selected wire can be dragged into place; they keep
  their offset when the line moves, *Reset* in the wire properties places them
  automatically again. `update_wire` takes `core_offset` and `cable_offset`
  ([connections](docs/features/connections.md)).
- **Plot boundary:** the boundary of the plot is drawn in the site plan corner by corner
  and its corners are dragged afterwards; all buildings have to stay inside it, the check
  reports rooms, roofs and cabinets outside it and the site plan draws them red.
  Commands `plot`, `set_plot` ([panel layout](docs/features/panel-layout.md)).
- **Georeferenced reference point:** a point of the plant with its easting, northing,
  height and coordinate reference system and the direction of grid north; the site plan
  shows the coordinates under the pointer and a north arrow, `list_buildings` the
  coordinates of the buildings, IFC exports the plot's name, latitude and longitude.
  *Site › Measure* measures distance and direction between two points. Commands
  `set_reference_point`, `locate`, `measure`.
- **A level in 3D:** a level clicked in the navigator while the 3D view is shown shows
  all rooms of that level side by side at their places, with their cabinets, floor
  slabs and stairs.
- **Project properties:** the name and value fields of the custom properties use the
  width of the dialog instead of shrinking to a few characters; the dialog can be
  resized, and a long list of properties scrolls. A renamed property is applied when
  its name field loses focus (Esc keeps the old name), so the text cursor no longer
  jumps to another property while typing.
- **Wires in 3D:** a wire starts in the opening of its connection point and leaves it
  along the direction the point opens in (up or down out of the upper or lower edge of
  a device) before it comes down to the cable duct, instead of running straight back
  along the device to the mounting plate. The generated connection points of DIN rail
  devices lie in their end faces below the screws (40 % of the depth above the rail
  instead of 75 %, in front of the screws), and the generated models of DIN rail devices
  and contactors show these wire entries. NH fuse switch disconnectors on busbars are
  wired into the clamps in their terminal compartments (57.5 % of the depth, entered
  from the end faces below the screws) instead of in front of their terminal covers,
  and the strips for 185 mm busbars are drawn with their fuses one above the other and
  the connection compartment at the bottom. Devices drawn as boxes (parts without a 3D
  model) show the openings of their connection points.
- **Structure boxes:** *Insert › Structure box* draws a rectangle whose devices take other
  function (`=`) or location (`+`) identifiers than the page (also installation site and
  product); only the aspects set on the box override the page, nested boxes resolve to
  the innermost. Devices follow when their main function moves into or out of a box or
  the box is moved, resized or changed (in one undo step); aspects set on a device stay,
  and a tag that exists already is refused instead of merging two devices. Tags on the
  page omit what the box shows; the symbol properties show where each aspect comes from;
  the structure check reports overlapping boxes and devices inside a box with another
  structure. Commands `add_structure_box`,
  `update_structure_box`, `list_structure_boxes`
  ([schematic](docs/features/schematic.md#structure-identifiers-iec-81346)).
- **Tag blocks clear of neighbouring symbols:** a tag block placed automatically that
  would run into a neighbouring symbol goes on the other side of its symbol, above or
  below, whichever is clear of symbols and wires; the tag of functions of one device
  side by side in a row is shown once, at the first of them (the surge protective
  devices `-F1` of the transformer metering examples no longer overlap). Tag blocks
  placed by hand stay where they are.
- Preserve imported plot-frame artwork and live page fields as reusable frames, separate from selectable page content, including canvas, frame preview and exports.
- PLC addresses that are not byte.bit addresses, such as imported card positions like `A1.3.1`, are compared as whole texts, so different addresses are no longer reported as duplicates.
- Keep the closing window responsive while preparing recovery data, with progress for the previous autosave, project, parts database and macro library.
- Reuse Insert center symbol groups and search results while scrolling, refreshing them when definitions, parts, search text or language change.
- Keep the Insert center responsive while scrolling large libraries by drawing only visible list rows and previews and reusing unplaced-function results until the project or catalog changes.
- Add live function cross-reference fields with native page links, multiline attribute flow and a shared reference query. Authored tag fields can retain reference placement without freezing sheet names.
- Expose native symbol definition reconciliation to importers, preserving local revisions and reusing equal definitions.
- Continue new page numbering after imported alphabetic subpages such as 20a and 20.a, within each section.
- Preserve explicit cabinet rotations through front artwork, meshes, pins, wire exits and drilling; expose orientation editing through the editor and plugin commands.
- Distinguish plugin defaults from explicit false for optional boolean form fields.
- Renaming a placed cable marker follows its explicit cable reference and keeps
  ordinary devices with a shared tag independent. Unambiguous cable material-owner
  references follow renames and are cleared when the cable is removed.
- Placed wire labels read live core, cable, wire number or colour values, retain
  their layout through routing splits, joins, rotation and portable copy/paste,
  and can be edited in wire properties or the shared `update_wire` command.
- Cable properties in symbol attribute blocks and placed annotations follow the
  linked inventory entry, including custom marker captions. Placed part properties
  show the selected article consistently with attribute blocks and exports.
- Cable tag entry commits on Enter or leaving the field; empty, duplicate and
  invalid tags leave the inventory and drawing references intact. The editor and
  table command share validation, including released drawings.
- Explicit cable markers follow the current cable article through property,
  table and catalog edits, including when their displayed caption is customized.
- Cable renames keep explicitly linked drawing markers, connection definitions,
  cable definition lines and inactive options synchronized; shared ordinary
  device tags stay separate. Portable copies retain the cable association.
- Keep frame references to the previous, next and last sheet current within their section, including schemes whose numbering starts above one.
- Keep page and project property blocks live in drawing graphics, expose local sheet numbers and section page counts, and retain editable page defaults in reusable page templates. Offer page and project fields in the symbol editor's property picker.
- Advertise parallel cable-core support to external importers so a newer verification CLI cannot mask an older running editor.
- Resolve portable macro parameters in symbol graphics, pin labels and library defaults as well as placed instance data.
- Keep imported cable symbol article references current when choosing or typing a new cable part, while preserving ordinary device selections.
- Preserve explicit function article lookup when an ordinary device and a cable share an authored tag, without duplicating cable material.
- Retain distinct parallel cable cores between the same terminals in physical connections and regenerated cable reports.
- Preserve owned cable definitions, catalog parts and core assignments when copying circuits or inserting macros, with fresh consistent tags.
- Include imported project cable parts in the cable picker, preserve local catalog overrides, and expose the same available parts through the shared registry.
- Apply declared catalog cable diameters when selecting a part, return to the routing estimate when the new part has no valid diameter, and expose cable part application through the shared plugin command.
- Keep missing lengths of cable sold by metre as unknown material quantities and prices. Retain known partial totals and identify the cables that need a length through the shared project check.
- Preserve individual wire junction policies when inserting imported macros into existing drawings. Keep existing implicit contacts, trace imported physical routes, expose editable policies through the shared API and wire properties, and preserve different conductor properties during cleanup.
- Preserve device properties, material owners and literal extra quantities when inserting portable macros. Keep local counts when extending an existing device and reserve incoming tags before assigning collision replacements.
- Keep cabinet-only devices in the device and material lists independently of their extras. Count undrawn individual cabinet terminals once and keep their quantity stable when the corresponding schematic terminal is added.
- Preserve cabinet material ownership independently of mounting geometry. Exclude duplicate physical articles or whole devices from the BOM, retain editable material-only devices, and derive optional rail spacers from actual support height.
- Preserve literal additional-article quantities, including zero, without multiplying them by terminal positions. Keep primary material growth for newly drawn terminals, avoid counting physical cabinet articles twice and expose quantity modes and physical article bindings through the shared API.
- Retain explicit cabinet mounting origins and unnumbered single-part footprints without adding implicit plates, repeated terminal strips or accessory stacks. Keep open assembly routing free of invented walls and count explicit plate articles.
- Place individual terminals with their own parts and physical routing points while retaining whole-strip placement for existing projects.
- Represent open mounting assemblies and explicit mounting plates without invented enclosure geometry. Retain instance mounting datums, support vertical DIN rails, carry mounted descendants on moves and resize operations, and preserve mounting references in portable and pattern copies through the shared panel API.
- Convert every digital channel of complete PLC modules when changing the station address scheme, synchronizing linked views while retaining custom address text and signal names.
- Preserve PLC channel addresses when changing only hardware metadata. Offer explicit readdressing through the shared API and avoid inventing PROFINET ports for imported CPUs with no network data.
- Count every logical channel of complete PLC modules in part functions and reserve-function checks. Recognize analog part functions in hardware descriptions and exclude occupied module channels from the unplaced navigator even with custom addresses.
- Preserve card-relative PLC channel numbers across split electrical symbols and sheet reordering, including continued projects imported before explicit channel indices were stored.
- Link multiple PLC channel representations into one logical I/O entry, prefer electrical pins for navigation, and synchronize channel edits across views, including property edits and configuration import. Keep copies on other device tags independent.
- Edit the selected channel's address, signal name and comment in the PLC overview without overwriting its module or other channels. Keep row identity stable while addresses change and respect released pages.
- Preserve complete PLC module symbols with independent channels, physical pin mappings, editable addresses, signal names and comments. Configure and exchange their channels through the PLC table and shared API.
- Load external plugin folders from Manage plugins and remember them for later launches. Clear previous Find results after successful plugin commands.
- Clear cached Find results when opening or creating another project.
- Let wires and connection definitions be selected inside decorative symbol bounds.
- Trace conductor attributes through valid wire contacts and expose physical wire routes to plugins.
- Preserve editable conductor types in wire properties, connection tables, API and reports.
- Add editable, flowing symbol attribute blocks that resolve current function and part properties in drawings and exports, with library defaults for new placements.
- Select an assigned part independently for each device function, retain the selection when earlier parts are removed, and report removed selected parts. Expose live function manufacturers, selection text and batch attribute inspection to plugins.
- Keep explicitly placed function text linked to editable instance data, retain user-symbol function text defaults on placement, and avoid a duplicate automatic annotation.
- Preserve locally displayed product designation levels on imported symbols, and update them when the device is renamed. The symbol editor and plugins can choose the displayed level count.
- Keep directional imported ports and explicit wire junctions from shorting circuits at side crossings or attaching wires to intermediate device ports. Preserve authored wire endpoints and internal jumper rails, and use port directions when adding new automatic connections.
- Preserve physical wire targets through imported junction paths and drawn branches, and keep internal component bridges out of manufacturing connections. Junction paths remain editable in the symbol editor and through plugins; `list_connections` exposes the resulting pin-to-pin wiring.
- Let imported conductors retain separately placed annotations while keeping their editable wire and cable properties.
- Preserve editable fluid port functions on user symbols independently of their connection point numbers.
- Keep scoped interruption points electrically separate while preserving their displayed names and scoped cross references.
- Connect intermediate terminal attachments along continuous jumper rails, and expose their net membership to plugins.
- Keep decorative imported artwork and plot frames from blocking automatic connections and wire routing.
- Preserve device assignments and catalog parts in portable macros, and render their bundled symbol definitions in previews before insertion.
- Preserve transparent and palette PNG images in PDF output, and support source plot frames and component-name fields on imported pages.
- Keep custom symbol definitions with portable native macros, preserve local edits on insertion, and distinguish internal jumper attachments from physical terminals.
- Expose macro insertion and native net membership through plugins, and accept large CLI parameter objects from JSON files.
- Let imported parts select project symbol definitions across editor, CLI and MCP placement, and retain vendor source records with projects.
- Preserve embedded bitmaps in imported symbol libraries, including rotated and mirrored instances on the canvas and in SVG and PDF output.
- Preserve the connectivity domain of imported fluid and process symbols so their ports stay distinct from electrical connections.
- Keep imported property text angles and pin designation fields editable and linked to their placed symbol.
- Support imported secondary device functions and local junction paths without adding spurious main functions or device endpoints.
- **Accessories from macros:** a macro can list in `device_part_additions` the literal
  accessory articles of its devices to add when it extends an existing device; the other
  articles and the local quantities of that device stay as they are.
- **Reusing failed route searches:** with the routing rule `reuse_failed_searches` (off by
  default), a search that found no route is not repeated when later routes only fill the
  channels.

## [0.1.1] - 2026-11-08

- **PV arrays on roofs:** rows of solar modules on every roof shape, parallel to a slope
  on rails and roof hooks or on a flat roof tilted or east-west on ballasted mounting
  bases. The mounting material (rails, connectors, roof hooks, end and middle clamps,
  mounting bases, ballast, wind deflectors) follows from the modules and goes into the
  bill of materials with them; it comes from a mounting system of the parts database
  or from generic parts. New shipped catalogs `longi` and `jinko` with PV modules; the
  check reports arrays across a ridge or off the roof, over roof windows or each other.
  Commands `add_pv_array`, `set_pv_array` ([panel layout](docs/features/panel-layout.md)).
- **PV strings:** the modules of a PV array in series and in parallel as strings on the
  MPP trackers of inverters and charge controllers, with their highest, mean and lowest
  voltage, currents and power at the design cell temperatures; the report *PV strings*
  lists them, the check reports strings above the input voltage of their inverter or the
  system voltage of their modules, outside the MPP range, beyond the trackers or their
  currents. Commands `add_pv_string`, `set_pv_string`, `pv_strings`
  ([panel layout](docs/features/panel-layout.md)).
- **Doors and windows open either way or slide:** hinges at the left or right, opening
  into or out of the room, or a sliding leaf; drawn so in the floor plan and the wall
  view, the check keeps the way of sliding doors free. Command `set_wall_opening`,
  `opens` for `add_wall_opening`.
- **Site in the navigator:** the site at the root above the buildings shows the site
  plan of all buildings or the whole plant in 3D; a click on a room keeps the 3D view or
  shows its floor plan; new buildings and levels from the context menus.
- **Flush-mounted cables, wires and tubes in rooms:** each line is laid surface-mounted,
  flush-mounted in the walls or in the floor (a project default in the routing rules,
  set per line in its properties or with `set_laying`). Flush-mounted lines run in slots
  of a configurable depth along the installation zones, preset to those of DIN 18015-3
  and editable (`installation_zones`), or down into the floor and along its zone.
  *Show › Installation zones* shows the zones see-through, *Show › Open walls and
  floors* sees through walls and floor slabs to the lines in them
  ([panel layout](docs/features/panel-layout.md)).
- **Stairs and roofs of buildings:** stairs from level to level, straight, turned once
  or twice at quarter landings, with a half landing or spiral, their steps from the
  difference in height; flat, shed, gable, hip and pyramid roofs with roof windows. A
  roof lower than the ceilings below it slopes them, also on several levels: rooms get
  different heights at different places, their walls end under the slope, and the
  check reports cabinets and wall items above it. *Show › Whole building* shows a
  building in 3D with its floor slabs, stairs and roofs. Commands `add_stair`,
  `set_stair`, `add_roof`, `set_roof`, `add_roof_window`, `set_roof_window`
  ([panel layout](docs/features/panel-layout.md)).
- **Outlets, switches and heating circuit manifolds in rooms:** *Insert › Outlets,
  switches, heating* places socket outlets, data and antenna outlets, switches, push
  buttons and room thermostats at their mounting heights, heating circuit manifolds
  (2 - 12 circuits) and single-room control boxes; generic parts and the new shipped
  catalogs `gira` and `cosmo`, more KNX push buttons in `mdt`. Example 16
  (`office_building`) shows them with a stair and a roof.
- **Rooms onto levels in the navigator:** in *Enclosures and rooms* rooms are dragged
  onto a level of a building to stand on it; a selected level takes the rooms made with
  *New room*, and the context menu of a level offers *New room on this level*
  ([panel layout](docs/features/panel-layout.md)).
- **Updates in the editor:** when it starts, the editor looks for a new release on
  GitHub in the background, downloads it, checks it against `SHA256SUMS` and installs
  it: the Windows setup runs silently when the editor is closed (*Restart and update*
  in the status bar starts it again afterwards), an AppImage and the macOS apps are
  replaced at once; packages of a distribution are only told of the new version.
  Without a connection nothing waits. *File › Help › Check for updates* looks at any
  time; *Settings › Updates* and `OPENECRAFT_NO_UPDATE_CHECK` switch the check at start
  off ([installation](docs/installation.md#updates)).
- **Docker images of the servers:** the parts server and the project server are
  published as `ghcr.io/nilres/openecraft-parts-server` and
  `ghcr.io/nilres/openecraft-project-server` with every release (`<version>`, `latest`)
  and every push to master (`edge`); `installer/docker/compose.yaml` starts both
  ([installation](docs/installation.md)).
- **Directed T-junctions (target tracing):** *Insert › Connections › T-junction*
  places a junction where three wires meet that names the device the two wires of the
  connection start from and the order of their targets, with four directions and four
  variants each as in the connection symbols of EPLAN; the connection list, diagrams,
  panel wiring and harnesses follow it, connections without one keep the schematic
  order. The junction can be drawn as a dot without losing its routing, turns and
  mirrors with the drawing, is kept in the project file and the undo history, and is
  checked against its wires (*Connection symbols* check). Commands `add_t_junction`,
  `update_connection_symbol` and `list_connection_symbols` for the command line and the
  MCP server ([#96](https://github.com/nilres/OpenECraft/issues/96)).
- **Corners for automatic wiring:** *Insert › Connections › Corner* places a connection
  symbol with two arms at a right angle; with *Auto-connect* on, connection points that
  face the free arms of a corner or a T-junction are wired to it when the symbol or the
  device is placed or moved, so a corner at the meeting point of two connections wires
  both of them in. Command `add_corner` (with `autoconnect`), and `autoconnect` takes
  connection symbols too ([#96](https://github.com/nilres/OpenECraft/issues/96)).
- **Directed crossings and bridges:** *Insert › Connections › Crossing* connects the two
  wires crossing at its point (unconnected without one) and leads each end of its
  vertical or horizontal line straight on first and across second, in two variants;
  *Bridge* leads a connection from one side to the three others, the opposite side
  first. Both follow the connection symbols of EPLAN, can be drawn as a dot and keep
  their routing, and the check reports a connection its symbols wire in a loop. Commands
  `add_crossing` and `add_bridge` ([#96](https://github.com/nilres/OpenECraft/issues/96)).
- **Editor:** wires attached to moved items stay square: they slide along their rails,
  or get a jog where they cannot. Connection definition points and cable definition
  lines stay on their wires.
- **3D routing in cabinets without cable ducts:** their wires are no longer laid
  along the mounting plate (through the devices and each other) but routed in 3D from
  connection point to connection point, like the wires of a room: clear of everything
  by half their thickness, bent with their radius only, each on a way of its own. A
  wire that finds no such way is reported as an error instead of being drawn.
- **3D routing:** a route leaves a connection point that lies inside the box of its
  device straight through that box, never through another device to the room behind
  it; its last bend may lie where the straight way into
  its end begins; the straight way out of every connection point and cable entry stays
  free until its own route is laid; a cable between two cabinets that stand in no
  common room is routed to a cable entry in each of them; every cable takes an entry of
  its own; in the 3D view a cable passing from one cable duct into the next keeps under
  the cover of the first.
- **Bend radius in the 3D view:** ways laid side by side change lanes on a slanting
  piece of a stretch instead of a step at the corner (which was rounded with a radius
  of a millimetre or two); a route is drawn straight out of its connection points, its
  first corners moved onto that line, instead of with a kink onto the routing grid; a
  jog shorter than the bends of its corners is an S-curve of the bend radius also where
  the stretches before and after it lean; bends are drawn as fine arcs, so that ways
  round one corner are not pushed apart where only their drawn arcs met; a cable ends
  on its bend where its cores part right behind a corner.
- **3D routing, crossings:** routes that come together lie side by side, a route no
  longer runs across another one (only on its own way out of a connection point, or
  where it comes up to the device the other one ends at, and there it goes round the
  other one too where that costs little); the way out of a connection point is shared
  only by a route out of a point right beside it; of the wires of a cabinet as thick
  as each other the shortest is routed first, so that between two devices the inner
  conductors lie nearest to them and the outer ones go round them. Two wires that
  still cross right at a device are lifted over each other more sharply than their
  radius allows.
- **Cable entry flanges:** the cables through one flange go through its membrane side
  by side, each at a place of its own (the cable's thickness and a centimetre apart,
  the free place nearest to where the cable heads) instead of all through its middle;
  the cores of a cable part within the box of their ends, so that a core no longer
  swings out past its terminal into the bars it sits on.
- **Busbar holders in the 3D view:** drawn at the drilling positions of the plate (a
  holder 25 mm from each end and every 250 mm) instead of every 400 mm, and moved
  beside the devices that sit in the bars (current transformers the bars pass through)
  instead of through them. The bars, their holders and the boxes of busbar terminals
  and strip elements without a model were wound inside out: the view showed their
  far faces, which flickered against the holders behind the bars and the plate.
- **Messages of the 3D routing:** a message about a cable, hose or wire (not
  routable, bends too tight, frozen route lost, hose too short) points at a connection
  point of it: a double click in the messages pane jumps to the schematic. The 3D
  view marks a cable, tube or wire that could not be routed (and so is not drawn)
  with a red note at each of its ends, with the reason.
- **Busbar terminals in the 3D routing:** each terminal of a strip across the bars is
  a solid of its own: a wire to one of them goes round the others instead of through
  them (a cable whose cores end at several of them comes up through those). Terminals
  closer than 30 mm along the bars are entered from the front: their points facing a
  neighbour leave to the front, as a wire has no way out between them.
- **Cores at busbar terminals:** a cable ends clear of the device its cores go to,
  and the cores to terminals one above the other on the bars pass the lower terminals
  in front of them instead of through them. In example 13 the supply cable comes to
  its busbar terminals from below, through a gland in line with them, instead of
  looping round the field to come down onto them.
- **3D routing, ends:** a route comes into an end against the direction it leaves it
  in also where the way out is a single cell (it could run past the connection point
  and back into it); where the way straight out of an end is barred and the route
  starts from the cell beside it, the way out must be long enough for an S-bend of the
  bend radius onto that line; cable glands of the examples lie in line with the
  connection points they serve.
- **Busbar systems:** the systems of bayed enclosures that meet at their common side
  are one system (devices on it are connected by its bars in either enclosure); a
  section shorter than the system is wide lies along its bars; the connection points
  of repeated accessories (a current transformer behind each pole of a strip) are told
  apart by their number (`2S1`).
- **Parts:** current transformer sets with their connection points (primaries through
  from the bottom to the top, secondaries on a terminal block), the leads of the
  transformers behind NH strips.
- **Examples 13 and 14** rebuilt so that every conductor can be laid: power flows
  through the fields from one device into the next, busbar cross-sections run over
  bars (transformer sets in the busbars, the distribution busbar through both cabinets,
  coupling switches fed from busbar terminals), taps to small devices have their own
  cross-sections; the string fuses of the generator junction box of example 11 stand
  above their terminals.
- **Buildings:** buildings with levels and shafts in the plant; rooms stand on the
  levels and move with their building, shafts and links between buildings (cable
  trench, conduit, cable bridge between building entries) carry routes from room to
  room; devices go on the outside of the walls and on the roof; a Buildings pane with
  a site plan, the plugin `buildings` with its commands, a check and example 15.
- **Servers:** a very long project or manufacturer name no longer overflows the stack
  of the access check (wildcards of grants and report blocks are matched without
  recursion), and failed sign-ins with an empty user name are no longer counted twice
  against the client. Two sign-ins of one user at the same time on the parts server
  both keep their session, and a sign-in no longer brings back an account deleted or a
  password changed meanwhile. Replies to review comments on the project server keep
  the name of their author only while unchanged, so nobody writes under another name
  by putting a reply before theirs.
- **MCP server:** the project files of `batch_project_properties` (`files`) and the
  macro libraries of `generate_pages`, `update_macro_boxes` and
  `generate_preplanning_pages` (`macros`) must lie in `OPENECRAFT_MCP_ROOT` like all
  other files; folder ids of the vault tools are no longer taken for paths.
- **Parts server:** importing parts that exist already (CSV, BMEcat, EPLAN XML) keeps
  their data sheets, pictures and other files instead of removing them.
- **Project archives:** documents and images of the same name are numbered inside
  the `files` folder (`files/2 …`) instead of in a folder `2 files` of their own.
- Use the DIN-rail clip position from imported mounting data when placing cabinet devices. Matching Beckhoff terminal housings and the EK1100 use the documented 63.8 mm rail datum.
- Snap cabinet devices flush to a nearby neighbor on the mounting plate while placing or moving a single module. The placement preview shows the snapped position.
- Show imported EPLAN artwork on cabinet fronts. An assigned front view takes priority, followed by a mounting representation and then a fitted overview illustration.
- Place successive imported PLC channels from a single card entry in the Insert center; when a card fills up, placement continues on a new device.
- Link PLC channels placed from the symbol library to their uniquely matching catalog article, so the physical card appears once in the cabinet's devices-to-place list. Opening an existing project or reimporting the article also recovers unassigned cards.
- Import Beckhoff analog signal and reference terminals as one PLC channel with a symbolic name such as U1, keeping both wire endpoints and the source data type.
- Import single-channel EPLAN digital I/O representations as native PLC points with editable addresses, physical terminal designations, and one parts-list entry per card.
- Reuse unchanged symbol drawings during part dragging and schematic rendering, including large imported EPLAN libraries.
- Import embedded 2D graphics from EPLAN window macros into the project symbol library. EDZ parts carry their converted variants and per-variant diagnostics through the parts server.
- Import additional SPECIAL contact forms and verified reciprocal potential transfers. Report unresolved source objects and their terminal designations per representation. Explicit reimport preserves placed wire endpoints and instance pin labels when compatible contacts are added.

## [0.1.0] - 2026-11-04

The first release: an electrical CAE editor for Windows, Linux, macOS and the browser,
with a command line, an MCP server, a parts server and a project server.

- **Schematics:** device-oriented pages with live cross references and contact images,
  structure identifiers, page sections, macros with variants and a configurator;
  potentials, cables with cores and automatic wire, device and page numbering.
- **Symbols:** about 330 IEC 60617 symbols, NFPA / JIC, GB, GOST and JIS sets, fluid
  power (ISO 1219), P&ID, installation plans and single-line; a symbol editor.
- **Terminals, plugs, PLC:** multi-level terminals with accessories, plugs, PLC tag
  tables for TIA Portal, Studio 5000, TwinCAT, CODESYS and more, marker export.
- **Connectors:** the plug window shows the pin-out of a plug on the mating faces of
  both sides, coloured by the wires and cable cores at the pins (also as SVG export);
  connector parts for M5, M8, M12 (signal, fieldbus, Ethernet and power codings),
  M16, M23, M40, 7/8", GX aviation connectors, valve connectors, D-sub, DIN 41612,
  IDC, wire-to-board housings, pluggable terminal blocks, RJ11 / RJ12 / RJ45, BNC,
  heavy duty inserts, sealed connectors for mobile machines, CEE, appliance couplers,
  mains, installation, PV and battery connectors; pin layouts with inner rings,
  column numbering and free pin positions; ribbon and flat cables with a check of the
  cores on IDC connectors; example project 12 shows them.
- **Reports and checks:** live report pages, graphical terminal, cable and plug
  diagrams, drawn forms, a project check with message management and a check for
  open wire ends.
- **Editor:** an EPLAN-style ribbon that folds groups into menus when space is short,
  dockable panes per workspace with standard workspaces to return to their default
  arrangement, an Insert center, a properties pane, key tips,
  command search; unsaved changes are kept and asked for on every way out; released
  and locked pages are read only but selectable; crossing selection, zoom commands,
  contextual help (F1) and rebindable keys for every page action; pages and sections
  are dragged in the Pages navigator with a drop marker and the resulting name shown.
- **Panel layout:** devices at real size in 2D and 3D, virtual wiring with duct fill,
  drilling and NC data, enclosure climate, line-ups, rooms and 3D routing; wiring and
  mounting assistants for the workshop. In a room's floor plan cabinets turn in place,
  cabinets in a bad place are drawn in the warning colour with the reason on hover,
  inner walls end on the room walls, and the layout checks are shown below the view;
  rooms and enclosures with content are deleted only after a question. Opening a project
  analyses it in the background with a window showing the step and the route it is
  at; the 3D routing searches several times faster and is kept while an edit changes
  none of its routes; after an edit that does, it is searched in the background (the
  status bar shows it, the 3D view keeps the earlier routes until then), so editing
  a project with rooms no longer stalls the editor for seconds. Exports, reading 3D
  model and parts files (STEP, IGES, Parasolid, EDZ, …) and the autosave run on another
  thread too; the status bar shows what is running. Pipes and cables in a room keep to
  its walls and ceiling instead of crossing it, and their bends keep the bend radius
  apart. The 3D view is drawn by the graphics card (OpenGL 3 / WebGL 2, with a depth
  buffer and anti-aliasing; Settings › Appearance switches it off), and drawn by the
  processor it keeps what it shows between frames: large rooms turn smoothly. Moving in the
  3D view: the wheel zooms at the pointer and walks on into a room, Shift+drag pans as the
  right button does, a double-click turns the camera to what was clicked and closes in,
  W A S D / the arrow keys and Q E move through it (Shift: faster), and a bar in the view
  has the standard views (front, left, right, rear, top, isometric) and *Fit* (`Home`). Devices without a 3D
  model of their own get a detailed, coloured one by what they are (pumps, vessels,
  valves, heat pumps, inverters, rack batteries, …); devices of the bundled catalogs
  (Victron, Pylontech, Hager, DEHN, Beckhoff, Phoenix Contact, Siemens) are drawn after
  their product photos and wired to their real terminals: the Pylontech batteries
  to the power terminals and ports on their front, the Victron devices from below,
  the Cerbo GX at its row of connectors, Beckhoff terminals at their spring contacts,
  surge arresters with the earth at the bottom, 19-inch devices at the rear; DIN rail
  models have a screw at every connection point; terminal blocks are drawn slice by
  slice with their stepped profile, wire entries, pushers or screws and marker fields
  (generic terminals, end covers and end brackets sized after Phoenix Contact PT, PTPOWER,
  D-ST, D-PT and CLIPFIX), between end plates and end brackets at both ends of every strip, and cable ducts with slotted walls and their
  cover; cables in the 3D routing end at the
  connection points their cores land on and part into their cores there; routes leave the devices they end at
  instead of running through them; the routes of a class are searched on several threads
  at once (with the same result), a selected cable or tube shows its properties like a
  wire with its cores and the connection points they join (picked in the 3D view and on the plate); a cabinet opened from its room is fitted into the view. The 3D view hides the
  walls in front of the camera or the
  ceiling on request; the opacity of the walls is a setting. Wires are drawn in their
  colours and, like cables and tubes, in their real thickness as round tubes bent round
  their corners with their bend radius, from the plate up to their
  connection points; cable cores are drawn with their cable. Routes keep half their
  thickness from what is around them and turn where their bends have room, cables keep
  out of cable ducts too small for them; View › Open cable ducts leaves out the covers
  of the ducts. Wires, cables and tubes that run together lie side by side, each on a lane of its own
  (in a cable duct packed in rows from its base, never over its cover), and where wires and cables pass
  through the wall of a duct its fingers are left out; where they would still run inside or through each
  other they are pushed apart, one over the other where they cross, inside the walls of their cabinet and
  out of its devices. Wires on one terminal or on terminals closer than they are thick leave them
  straight, side by side, instead of hooking round each other where they come out of a duct. The 3D
  view lays them out on another thread, several times faster, with a progress box while it does (it
  shows them as routed until then). Cables and tubes keep apart from each other in free air already when they are
  routed. A cable duct too small for its wires to lie side by side is an error of the project check.
  The fill level of a cable duct counts the cables and tubes routed through it as well as its wires,
  against the cross section inside the duct, also for the ducts on the walls, ceiling and floor of a
  room; cables and tubes keep out of the stretches of a duct they would fill above the limit.
  A cable ends a little before the device and its cores part from there in smooth curves, each coming
  into its connection point from the side its wires leave it; cables and wires run on through the cable
  glands, wall penetrations and cable passages between cabinets and rooms in one piece, bent round
  there; pipes and hoses end at the nozzles of the devices' models (suction and pressure nozzle of a
  pump, the nozzles of a vessel, both ends of a valve), coming straight out of them; a valve, meter or
  check valve in a pipe is taken as mounted with its inlet towards the pipe that feeds it. Cables
  through one gland pass it side by side; the cores of a cable are as thick as its diameter tells and
  part from their places round its axis. Wires in a cabinet without cable ducts leave their devices
  in the direction of their connection points and run round the rows of devices instead of behind or
  through them; wires leave their own devices over them, not through them. Wires, cables and pipes
  laid side by side are pushed at most a few times their thickness from their routes.
  The 3D routing measures the room around a route from the devices, walls, mounting
  plate, door and room walls themselves (thin busbars and rails between the cells of its
  grid included), so cables and pipes keep half their thickness from all of them, and
  from each other, everywhere: a route that cannot is not routed, and the project check
  reports it as an error that says to move its ends or make room for it. A route leaves
  its device, cable gland, nozzle or wall penetration straight on for its bend radius,
  runs two radii between two bends (the arcs of both fit between), turns only where its
  arc keeps clear of everything too, changes lanes with an S-bend (checked and drawn as
  one), and near its ends converges with the routes to the same end; the thickest cables
  of a class are routed first. In a cabinet a cable enters and leaves a cable duct through
  the slots of its walls, never through its base or its cover, lies in a duct over the rim
  of its walls and under its cover, and keeps half its thickness off the ducts it runs
  along outside them; in a 19-inch rack cables run along the space beside the mounting
  rails and leave it for their devices; in a room, running through the open space costs
  the more the farther from its surfaces, so cables and pipes keep close to the ceiling
  and the walls. The 3D view holds wires and cables in that band of a duct where they
  cross its walls (and leaves out the fingers they pass), cuts a duct's walls where
  another duct joins it, and brings a wire down before the next duct instead of into it
  through its cover, down beside the hinge of the door before the duct along the plate's
  edge, and straight through a cable passage for its bend radius on both sides. A cable
  takes the nearest cable gland whose clamping range fits it and that no other cable
  took, the thickest cables first, and a route whose way into its end runs beside it
  changes lanes into it with an S-bend. A connection takes the cross-section of a wire
  drawn with one at its connection point (a tap off a busbar) rather than the busbar's.
  Every wire, cable and tube has a least bend radius, a multiple of its thickness from
  the routing rules (wires and cables four times it, as laid fixed; hoses five times it
  or their own; pipes one and a half times it, a long-radius elbow), shown in the route
  and wire properties: the 3D view bends every corner with it, and corners too close for
  separate arcs as one smooth curve no tighter than it where the stretches around
  allow; wires through one cable passage pass it side by side, and two wires on one
  terminal leave it side by side. The wires of a room are routed in 3D between the
  devices on its walls (a room has no mounting plate to route them along); wires routed
  in 3D keep apart from the cables and from each other like cables do, outside the ducts
  and routing paths; cables and tubes are routed before the wires of a class; and a
  route comes up to another near its end only where that route is near one of its ends
  too (cables converging on one gland or terminal), not across its run. The 3D view
  keeps the wires and cables out of the walls, bases and covers of the cable ducts
  (crossing the walls where they are held above the rim), lays the cores of a cable
  where they part as they are and the rest clear of them, joins the legs of a route at
  a cable gland with the corner before it in line instead of a slanted run, and lets
  the cables of a rack run behind its 19-inch panels. A test of the editor checks that
  nothing drawn in the 3D views of the example projects clips anything: other wires,
  cables and pipes (beyond the overlap the layout leaves where they are packed: a
  millimetre and a half between wires, two and a half millimetres where a cable or pipe
  is involved), the ducts with their covers, the devices, the walls, plates and doors of
  the cabinets and the walls, floors and ceilings of the rooms. In the building example
  the incoming terminals of the main distribution feed the busbar they are mounted on,
  its feeder ducts are deeper, and the shunt sits between the first two Lynx
  distributors on the technical room's wall. A device standing on the floor of a room
  without connection points of its own is connected on top, where its terminal box is.
  Devices mounted on a busbar system are connected by its bars instead of wires. The title bar can show
  the frame time and the frames per second (Settings › Appearance). A placed device is shown in the
  panel layout or the 3D view from its context menu in the schematic. Pumps, tanks
  and other parts marked for floor mounting stand on the floor of a room; a pump or
  compressor without its own motor names its motor (property "Driven by") and is drawn
  coupled to it: through a shaft coupling (or a gear unit) in line, through V-belts (or a
  gear case) side by side, the motor turned towards it and raised on a riser. Pipe runs
  go on its walls, ceiling and floor, and hoses, pipes and cables are routed in 3D
  through the room and from its cabinets through their cable glands. Wall
  penetrations join neighbouring rooms: routes run from room to room through them
  (also through the rooms between), and the floor plan shows the rooms around the one
  shown, opened with a double-click. **19-inch racks** (42 U in 2000 mm) have mounting
  rails instead of a plate; switches, patch panels, servers, UPS and blank panels snap
  onto whole rack units, with a rack elevation report and the commands `add_rack`,
  `mount_in_rack` and `list_racks`. **Building entries** in outer walls bring the
  supply cable and the water main into the building: cables and pipes to devices
  outside the building are routed to them. Of several wall penetrations into the same
  room a route takes the nearest; cables and pipes ending at the same device (a heat
  pump) may meet there, also when the device is in a cabinet standing in the room:
  the cable comes in through the building entry and on through the cabinet's gland.
  Cabinets hanging on a wall are entered through the glands in their bottom too: a
  shaft below each gland, open to the front, stays free for the routes. A new enclosure system for **house connection
  boxes** (glass-fibre reinforced polyester with a hinged cover); in the building
  example the house connection box is such an enclosure above the cable entry, with
  the NH fuse base of the utility (fed from below) and the PEN terminal block inside,
  and a main earthing busbar beside it joins the PE busbar of the main distribution
  (main bonding conductor) and the foundation earth electrode, whose stainless steel
  lug comes out of the wall below it; the earth electrode is a new symbol.
- **Engineering:** conductor sizing (`size_wires` gives the wires behind protective
  devices the cross-section they need; fuse switch disconnectors protect at the rating
  of their fuse links), short circuit and selectivity, load calculation,
  EMC, ISO 13849-1 safety functions; wire harnesses with KBL (their wires stay assigned when pages or symbols move), fluid
  power, pre-planning. Fluid power and P&ID symbols for air receivers, dryers,
  lubricators, quick couplings, heat pumps and buffer tanks, the media hot water and
  heating water; symbols for energy meters, PV generators, hybrid inverters, inverter /
  chargers, valve actuators and motor-operated valves. A device drawn pole by pole (fuse
  holders, surge arresters, fuse blocks) may have as many main functions as its parts
  provide. Symbols for the motor operator of a circuit breaker and the voltage and
  frequency relay of a grid and system protection (VDE-AR-N 4105). The voltage drop of
  a cable takes the rated current of the part providing the function it feeds (the
  motor operator, not the breaker it sits on). A fuse switch disconnector with solid
  links isolates only: no protection, no selectivity. Cable entry flanges are ways in
  for the 3D routing like cable glands. The check `busbars` finds busbar systems whose
  devices join more conductors than they have bars (a short circuit); the 3D view and
  the 3D exports draw each bar of a busbar system on its own, at the part's centre
  distance, on holders reaching just across the bars (their own solids in the 3D
  exports). A busbar terminal strip across the bars puts each terminal on its own bar.
- **Revisions and review:** released pages, approval workflow, baselines with compare
  and merge, comments and redlining.
- **Parts:** a parts database with mounting data and 3D models (STEP, IGES, Parasolid,
  JT, IFC), BMEcat, EPLAN XML and EDZ import; a parts server with a data portal that
  shows the 2D front view and the 3D model of a part; the example parts, mounting
  material included, come with both; the manufacturer catalogs of the parts server
  (ABB, Beckhoff, DEHN, Hager with NH fuse switch disconnectors and energy meters,
  MDT, Phoenix Contact, Pylontech, Siemens, Victron, Weidmüller) also feed the example
  projects. Parts are dragged from parts management or the
  data portal onto a schematic page, imported into the parts database on the way when
  needed, and placed as a device with the part. Accessories that only work with other
  parts (auxiliary and signal contacts, contact blocks) know the parts they fit from
  either side, so one accessory serves many parts (the Hager CZ001 signal contact fits
  the residual current devices CDA440D and CCA216D): the data portal and the parts
  server show both directions, the device's Parts tab, the command line and the MCP
  server offer the accessories that fit its parts, the project check reports an
  accessory without such a part, and the panel layout and the 3D view mount them
  beside or in front of their part with their own terminals. CSV, BMEcat and EPLAN XML
  carry them; the building services example signals a tripped residual current
  device through its CZ001. An accessory can also be a base the part stands on (the
  univers N component module under an NH fuse switch disconnector: the device gets
  its footprint and depth) or be built into the part (the undervoltage release and
  the auxiliary switch of a circuit breaker: their terminals are on the breaker, and
  their coils count as functions of the accessory, not as a second breaker). An
  enclosure part delivered with its plinth (`Plinth: 200`) gets it without a plinth
  part of its own. The Hager catalog adds the parts of a transformer-rated metering
  with PV: the univers cabinet FR25S2 with lifting eyes, component modules for the
  connection point zone, NH1 switches and transformers, LT153, HA354, SPA811Z, L73M,
  NBN116, MCN306, the h3+ breaker HNT161GR with motor operator, undervoltage release
  and auxiliary switch, the NA protection relay EU400, HTG911H, EZM100 and the meter
  cabinet FP62ZG2; example project 13 builds the distribution cabinet of an apartment
  building with them. Several of one base part lie side by side along the part (the
  current transformers clipped in behind the poles of an NH fuse switch disconnector
  strip). The Hager catalog adds the LVSG strips NH00 - NH3 for 185 mm busbar systems
  with the LVZW150 transformers and LVZVA-V aluminium terminals, the busbar terminal
  KS30C for Al cables, h3+ P630 HNW401DR with motor operator HXW042H, the residual
  current circuit breaker CDB640E (type B), the cabinet FR24H2 and the cable entry
  flange FZ402; new catalogs `janitza` (UMG 604-PRO) and `loxone` (energy meter for
  1 / 5 A transformers, Tree); example project 14 builds the main distribution of an
  industrial plant with them.
- **Data exchange:** PDF, DXF / DWG, SVG; the panel as glTF, STEP, IGES, IFC, JT and
  Parasolid; ERP / PDM / PLM connectors and Autodesk Vault.
- **Teams and automation:** a project server with page locks, roles and Active
  Directory / LDAP sign-in; a command line, an MCP server for AI agents and plugins.
- **Security:** the servers check the token before they read a request's body, send
  security headers with every answer, end sessions 30 days after the sign-in (sessions
  of earlier versions end at once), count failed sign-ins per name and client address
  so that nobody locks others out, and do not tell which user names exist. The data
  portal page runs only its own script: files that can run scripts (SVG, XML) are
  downloaded instead of shown and only web addresses become datasheet links. A
  manufacturer user can no longer put parts into the catalog of another manufacturer.
  Importing XML nested thousands of levels deep no longer crashes the parts server or
  the editor, and archives unpacking to more than 1 GB are refused. On a project
  server without token and accounts only its own machine creates users; reviewers
  approve and comment in their own name only; managers of a project cannot lift the
  denials of the administrators; anonymous callers cannot work under the name of an
  account. Links of texts are opened and exported only for web and e-mail addresses.
  The Vault and EPLAN clients send their token to their own server only, the MCP server
  keeps its files in one folder (`OPENECRAFT_MCP_ROOT`) and plugin programs are
  stopped after 5 minutes without answer.
- **Languages:** English, German, French, Spanish and 16 more.
- **Packages:** Windows setup, deb, rpm, AppImage, Flatpak, snap, tar.gz, macOS disk
  image and the web version. Every package, the web version included, carries the
  license texts of OpenECraft and of the libraries and fonts it contains
  (`THIRD-PARTY-LICENSES.html`); release files come with `SHA256SUMS`. The EPLAN Data
  Portal is read with the personal access token of the EPLAN account only.
