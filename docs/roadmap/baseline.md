# Baseline: what OpenECraft has before the roadmap

What the code could already do when the roadmap started, so that no item builds again what exists. It replaces the
OpenECraft side of `docs/eplan-gap-analysis.md` (October 2026, merged here and removed on 2026-12-03); what EPLAN does
is in the [EPLAN reference](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/README.md), with a cited row for every function, and the state of each
function in OpenECraft is in the **Where** column of its row.

Back to the [roadmap](README.md).

## Areas at EPLAN level or beyond

These need no catch-up work; roadmap items in them move existing code to the new model
([phase 1 migration](phase-1-speed.md#migration-to-the-new-model), [D-R9](decisions.md#d-r9)) or extend it.

| Area | What exists (main modules of `openecraft-core` unless named) |
| --- | --- |
| Device model | Main and auxiliary functions, function definitions, function templates on parts, device selection, reserve contacts (`model.rs`, `functions.rs`, `properties.rs`, `parts.rs`) |
| Properties | Built-in property rows, user-defined and indexed properties, placement schemes |
| Structure identifiers | Four aspects, page inheritance, relative display, structure management, templates, work areas (`structure.rs`) |
| Potentials and connections | Potential definitions, wire colours and cross-sections inherited by connections, connection and cable definition points (`potentials.rs`, `conndef.rs`, `cabledef.rs`) |
| Panel layout | Enclosures, rails, ducts, busbars, cutouts, drilling and NC export, virtual wiring, duct fill, 3D routing, climate (IEC/TR 60890), CNC programs, copper bar bending, hand-off and feedback, glTF / STEP / IGES / IFC / JT export (`panel.rs`, `routing3d.rs`, `production.rs`, `manufacturing/`, `export3d.rs`) |
| Calculations (beyond EPLAN) | Sizing (IEC 60204-1), short circuit and protection coordination (IEC 60909-0, IEC 60364), selectivity, loads (IEC 61439-1), EMC, functional safety (ISO 13849-1), customer rule sets (`sizing.rs`, `shortcircuit.rs`, `protection.rs`, `loads.rs`, `emc.rs`, `safety.rs`, `rules.rs`) |
| Revisions and review | Approval workflow, baselines, compare and merge, comments, redlining, change requests, property-level change tracking (`revision.rs`, `compare.rs`, `review.rs`) |
| Project management | Project index, batch properties, subprojects, archives, verification and repair (`projects.rs`, `subproject.rs`, `archive.rs`, `verify.rs`) |
| Options and configurator | Model options and a configurator (`options.rs`, `config.rs`) |
| Translation | Project texts with a dictionary, PDF per language (`translation.rs`) |
| Automation | Plugin API with built-in and external plugins, command line and MCP server (`openecraft-api`, `cli/`) |
| Enterprise integration | Exchange layer for ERP, PDM, PLM, ECAD, MCAD, procurement and wiring machines with conflict detection (`integration.rs`) |
| Parts server | Data portal with storage, users and roles, catalogs, history, lifecycle, attachments, faceted search, web page, BMEcat import; parts manager; STEP / IGES / IFC / JT model import |

## Built on branch `eplan-parity` (October 2026)

Text formatting and placement; offline numbering of devices, pages and wires; graphical terminal, cable, plug and PLC
forms and drawn forms for every report with a form editor; check message codes, levels, acceptance and schemes;
project-wide find, page tree by structure and navigators of PLC, strips and plugs, unplaced functions and potentials;
multi-level terminals and jumper kinds; grid sizes, typed points, align, distribute, multiple copy, printing; PDF with
embedded Unicode fonts; configurable cross references, star and chain interruption points; EPLAN parts XML and xlsx
import and export; typed mounting data and assemblies; project templates, settings schemes, macro boxes with update;
accounts, roles per project and a read-only viewer; PLC navigator and exports for TIA Portal, Studio 5000, STEP 7
(SDF), TwinCAT 3, Control Expert and GX Works; pre-planning (segment tree, planned devices, templates, power budget,
page generation, CSV and Excel); PDF comment import and labelling schemes; NFPA, fluid, electronics and installation
symbols, GB, GOST and JIS sets with national device letters; nailboard drawings and a mounting assistant; shortcuts,
workspaces and docking panels (later the ribbon and panes of the editor shell).

**Not tested against the vendor software:** the PLC exports (SDF, TcGVL, XSY), the labelling scheme templates (CLIP
PROJECT, M-Print PRO, Brady, Murrplastik, Partex) and the PDF comment import follow published or common layouts; they
are starting points to check with users of those programs.

**Left open then, and where each is now:** EPLAN project import ([4.1](phase-4-parity/README.md#4-1)); part variants
([F13.5](phase-4-parity/13-parts.md#f13-5)); master data synchronisation ([3.8](phase-3-project-file.md#3-8));
several row kinds and symbols in drawn forms ([4.10](phase-4-parity/README.md#4-10), [C.5](content.md#c-5));
pre-planning macros with several representations ([F18.8](phase-4-parity/18-preplanning.md#f18-8)); 3D harness routing
([2.42](phase-2-object-model.md#2-42)); GOST symbols in ESKD proportions and older JIS symbols ([C.2](content.md#c-2));
manufacturer catalogs, a full manual and more languages ([C.4](content.md#c-4), [C.6](content.md#c-6),
[C.7](content.md#c-7)).

## Speed before the roadmap

Measured in October 2026 with the upstream `scale` example (`cargo run --release -p openecraft-api --example scale --
<pages>`: copies of the demo schematic pages with device tags of their own; release build, desktop with 32 threads),
the reference of decision [0.12](decisions.md#d-0-12):

| Step | 1,000 pages | 5,000 pages |
| --- | --- | --- |
| Analysis, first build | 152 ms | 829 ms |
| Analysis after a change of one page | 104 ms | 786 ms |
| All checks | 62 ms | 352 ms |

The netlist was made incremental per page then (`analysis::Cache`, a fingerprint per page; 73 ms instead of 259 ms
after a change of one page at 5,000 pages), checks run on several threads, 3D routes are kept while they stay valid and searched again on another thread (an edit of the
schematic of the building services example: 25 ms instead of 3.8 s),
and the browser stores projects in IndexedDB. Still global after a change were the assembly of nets over the pages,
the point-to-point connections, the panel wiring, the 3D routing and every check, all on the UI thread (about 1.3 s
per committed change at 5,000 pages). Items [2.4](phase-2-object-model.md#2-4) (incremental queries) and
[1.3](phase-1-speed.md#1-3) (analysis on workers) replace this cache rather than adding to it. The generated benchmark
of [1.1](phase-1-speed.md#1-1) (80,000 devices at 2,000 pages) measured a full analysis of 6.1 to 6.3 s on
2026-12-03; the difference comes from the content of the projects.

## EPLAN project import: what was known

EPLAN keeps projects in a proprietary database without a published format; reading it directly would mean reverse
engineering and is not planned (clean room). The route is EPLAN's own XML export of a project, which needs sample
exports from an EPLAN installation (decision [0.11](decisions.md#d-0-11)) and a mapping of EPLAN symbols to
OpenECraft symbols. Until [4.1](phase-4-parity/README.md#4-1) exists, projects migrate in parts: pages as DWG / DXF,
device, terminal and connection lists through the table import, parts as EPLAN parts XML.
