# Plan 3.25: Readable split files

Roadmap item [3.25](../phase-3-project-file.md#3-25) (readable split files). Design:
[ADR 0015](../../adr/0015-json-project-store.md) (accepted 2026-12-03), [storage.md](../../architecture/storage.md#storage),
[ADR 0001](../../adr/0001-object-ids.md). Lane C. Cited code is `arch/next` at `0f05c9ad`, read and not run.
**Assumption** marks what was not verified in code.

**Decided:** the JSON files are the one store (decision [0.18](../decisions.md#d-0-18), accepted 2026-12-03;
[JSON store only](../progress/README.md#json-store-only-decision-018)). 3.25 comes after 3.24 (the folder back on its
files) and before 3.26 (operation journal).

## Goal and done-when

The project's files are readable in a text editor and by AI agents, a change is made in one place, and the layout
stays fast at any project size.

1. **One change, one place.** Renaming a device changes one line of one file; moving a symbol changes one line of its
   page; changing a free text or a drawn line changes only the page's graphics file.
2. **Merges.** Two branches that move different symbols of a page, or change different devices of one group file,
   merge without conflict through the merge driver, and as plain text where the records are apart.
3. **File count.** A project of 2,000 pages and 80,000 devices has at most about 7,500 files besides its
   graphics files, documents and models (today 84,065; 2,000 page files and 5,000 device files at group size 16).
4. **Speed.** The benchmark of [storage.md](../../architecture/storage.md#speed-of-the-storage-layer) is not slower than
   its baseline for any step, and saving one changed device does not grow with the project.

## Current state (`arch/next`)

- **Split format** `crates/openecraft-core/src/storage.rs` (`LAYOUT = 1`, `RULES`, `split`, `split_since`, `join`):
  an index (`project.json` in the folder, `*.oecp` alone), `pages/<id>.json`, `data/<field>/<x>/<stem>.json` in 16
  folders, `data/<field>/order.json`, `data/<field>.json`. Every file is one line (`line`).
- **Rules:** `devices`, `strips`, `plugs`, `plc_cards`, `import_sources` are `Rule::Map` (one file per entry, named by
  tag plus 8 hex digits of its hash); `cables`, `harnesses` `Rule::List("id")`; `parts` `Rule::List("number")`;
  `symbols` `Rule::List("key")`; the rest `Rule::Whole`.
- **Keys:** the four device maps are keyed by tag (`Project::devices: BTreeMap<String, DeviceData>`), with ObjectIds in
  `device_ids`. Plan [2.2](2-2-structure-identifiers.md) PR 5 switches the store form to IDs (the "store form" of its
  point 7); the readable layout of devices builds on it.
- **Pages:** `Page` (`model.rs`) holds the engineering content (`symbols`, `wires`, `conn_defs`, `cable_defs`,
  `junctions`, `structure_boxes`, `macro_boxes`, `values`, `report`) and drawn content (`texts`, `shapes`,
  `dimensions`, `images`, `document`) in one struct and one file.
- **Folder:** `store/layout.rs` (`ProjectFolder`, `FOLDER_LAYOUT`) writes the split files beside `library/`,
  `documents/`, `models/`; the merge driver is `merge_project_file` (record by record over the split files).
- **Measured** (synthetic project of `storage/folder/tests.rs`, 2,000 pages, 80,000 devices): 84,065 files, 7 to 28 s for
  the first save, 871 to 1,113 ms to save one changed device, 415 to 538 ms for a save with nothing changed, 2.3 to
  6.5 s to open (ranges of 3 runs, [storage.md](../../architecture/storage.md#speed-of-the-storage-layer)).

## Target

```text
Plant A/
  Plant A.oecproj
  project.json                 index: layout version, page order, small project-wide fields
  pages/0.17.json              the engineering content of page 0.17 (always)
  pages/0.17.graphics.json     its drawn content (only when the page has any)
  data/devices/0.0-15.json     devices 0.0 to 0.15 (client 0)
  data/devices/0.16-31.json
  data/devices/3.0-15.json     devices 3.0 to 3.15 (client 3)
  data/devices/0.52.json       device 0.52 alone: a record above the size limit
  data/cables/0.0-15.json  data/strips/…  data/plugs/…  data/plc_cards/…  data/harnesses/…
  data/parts/SIE/3RT2015-1BB41.json   one file per part, as in the parts library (3.10)
  data/structure.json  data/layout.json  …   one file per project-wide area, as today
  library/  documents/  models/  journal/  history/  .cache/
```

### 1. Grouped records

| Records | Group by | File | Why |
| --- | --- | --- | --- |
| Keyed by ObjectId (devices, strips, plugs, PLC cards, cables, harnesses) | 16 records of the kind per file: a block of IDs reserved for the kind ([kind blocks](#grouping-key-open)) | `data/<kind>/<client>.<first>-<last>.json` | The ID never changes, so a record changes file only by the size rule or a relayout; the path follows from the ID; new records of a client append to its newest file |
| Keyed by part number | One file per part (decided 2026-12-03), in a folder per manufacturer prefix (the text before the first `.`; `_` without one) | `data/parts/<prefix>/<rest of the number>.json` ([part file names](#part-file-names)), the same file as in the parts library (3.10), so comparing a project's part with the library is one hash (3.13); a project uses hundreds of parts, not tens of thousands | Part numbers never change; readable; matches the manufacturer folders of the library |
| Project-wide areas | – | `data/<area>.json` | Unchanged |

- A group file is a JSON object keyed by ID (or part number), sorted, one record after the other.
- **File names tell what a file holds:** a range (`0.0-15`) is a group, an ID (`0.52`) is one record; an ID never
  contains `-`, so the two never clash, and the range also shows the group size.
- **Large records** above 64 KB in the canonical form get a file of their own, `data/<kind>/<id>.json`, and leave
  their group; one that shrinks below 48 KB goes back (no flapping at the limit).
- <a id="part-file-names"></a>**Part file names** (decided 2026-12-03). The part number is written exactly in the file
  (`"number"`, its second line); the file name is only a safe form of it, the same on every system and in the parts
  library. Characters no file system allows (`/ \ : * ? " < > |`, control characters, `%`) are written `%` and two
  hex digits; a trailing dot or space and the reserved names of Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`,
  `LPT1` to `LPT9`) get a `%` before them. A number with a lower-case letter, or whose name would pass 100
  characters, gets `~` and 8 hex digits of the BLAKE3 hash of the exact number, so two numbers that differ only in
  case never share a file on Windows or macOS. Readers take the number from the file, never from its name; `check`
  reports a file whose name does not match its number.
- **Order** of a list whose order means something (cables in the cable list) stays in `data/<kind>/order.json`;
  maps sorted by key need none.
- **Group size 16** by default, a project setting per kind in `project.json`: 1, 16, 64 or 256 (powers of 4, so a
  change joins or splits whole files). Size 1 is one file per record, with the same code, names and merge driver.
  With EPLAN's properties a device record grows from about 80 bytes today to an estimated 2 to 4 KB (50 to 100 set
  properties) or 10 to 20 KB (heavy devices); only set properties are written. Measured on 80,000 devices of
  90 properties each (Linux, local SSD, 2026-12-03):

  | Group size | Files | One file | `git status` | `git clone` | Rewrite one file (write, fsync, rename) | Edit 800 scattered devices: files changed, add + commit, repository growth |
  | --- | --- | --- | --- | --- | --- | --- |
  | 1 | 80,000 | 2 KB | 0.12 s | 8.1 s | – | 800, 0.66 s, – |
  | **16** | **5,000** | **35 KB** | **0.01 s** | **1.8 s** | **0.8 ms** | **800, 0.51 s, +9 MB** |
  | 256 | 313 | 565 KB | 0.01 s | 0.75 s | 2.3 ms | 313, 2.11 s, +43 MB |

  16 keeps a file readable whole (35 KB, about 9,000 tokens for an agent; heavy devices about 300 KB), a save cheap
  on a share and every commit small: git stores a new copy of each changed file, so a commit touching a 565 KB group
  for one device stores 565 KB. Its 5,000 files cost little: the open cache is checked against the size and time of
  each file from the folder listing, so a normal open reads none of them. Size 1 costs more in git (4 times the
  `git add`, 6 times the clone), in zips (47 % larger), on Windows, shares and sync tools (not measured here), and
  gains per-file history (`git log` of one device) and merges of different devices that never touch one file; it
  stays a setting for teams that want that. 256 is for very large projects on slow shares.
- <a id="grouping-key-open"></a>**Grouping key: kind blocks (decided 2026-12-03).** Every kind of object takes its
  ID from one counter (`Project::new_id`, about 125 calls in `openecraft-core` outside tests on `arch/next` `0f05c9ad`), so a plain range
  of 16 IDs would hold about one device. IDs stay unique across all objects ([ADR 0001](../../adr/0001-object-ids.md)),
  and a grouped kind (devices, strips, plugs, PLC cards, cables, harnesses) takes its IDs from a block of aligned IDs
  reserved for that kind from the client's counter, as large as the kind's group size; when the block is full the
  next free aligned block is reserved. A group file is one block (`devices/0.112-127.json`), records made together
  sit together, and nothing changes as the project grows. The open block of each kind is kept with the counter on
  the computer (section 5), so the next editing session or command line run fills it instead of starting a new one.
  A block left half full (after a branch switch or a reclone) stays so; the next record starts a new block. Rejected: bits of the ID for the kind (IDs no longer unique
  without the kind, a kind fixed into the ID, a change of ADR 0001) and counter modulo N (records made together
  spread over all files, N grows with the project).
- **Changing the size** is a relayout command, committed on its own: every record of the kind moves to its new file,
  so open branches should be merged first and the command says so. The editor suggests a change (smaller groups when
  a group file passes about 1 MB, groups when a size-1 project passes about 20,000 files) and never changes it alone.
- **Fixed ranges, not dynamic groups.** Groups that split or merge by size (as a B-tree does) would move records
  between files when a neighbour grows, and two branches could split the same group differently, so git would show
  moves and conflicts that are not edits. Fixed ranges keep a record's path a function of its ID and the size set
  for its kind; the 64 KB rule takes single large records out of a group.

### 2. Engineering and graphics apart

The rule: **what any check, report, connection or cross-reference reads is engineering; what is only drawn is
graphics.**

| Engineering (`pages/<id>.json`) | Graphics (`pages/<id>.graphics.json`) |
| --- | --- |
| Page properties, structure, designation, frame, title block, scale, condition, report part, `values` | `shapes`: lines, rectangles, circles, arcs, hatches |
| `symbols` with their own texts (tag, function text), `wires`, `junctions` | `texts` that are free texts |
| `conn_defs`, `cable_defs`, `structure_boxes`, `macro_boxes` | `dimensions`, `images` |
| Path function texts and device boxes (read by analysis) | `document` (the reference of an embedded page) |

- **Assumption:** the split of `texts` and `shapes` above. PR 2 starts by listing every reader of each `Page` field in
  `netlist`, `analysis`, `checks`, `reports`, `references`, `functions` and `device_boxes`; a field any of them reads is
  engineering, also when the table above says otherwise.
- The graphics file exists only when the page has drawn content; removing the last drawn object removes it.
- Opening reads the engineering file of every page (analysis needs them all) and the graphics file only for a page
  that is drawn ([3.3](../phase-3-project-file.md#3-3), [3.27](../phase-3-project-file.md#3-27)). An edit of
  graphics only invalidates no analysis query ([2.4](../phase-2-object-model.md#2-4)).

### 3. Canonical writing

One writer (`storage::canonical`) for every split file, so the same project always gives the same bytes:

- **One property per line everywhere** (decided 2026-12-03): records, pages, and each placed object of a page
  (symbol, wire, shape, …), indented by two spaces per level. Length never changes the layout, so a property always
  sits on a line of its own, whatever its neighbours.
- **Points stay inline** (`"pos": [120, 80]`); a list of points has one point per line, so moving one bend of a wire
  changes one line.
- **Dense numeric data** (meshes, scanned plans) stays in native files beside the JSON (`models/`, `documents/`).
- **Key order:** `id` first, then `name` or `tag`, then the struct's field order.
- **Defaults are left out:** every field with a default gets `skip_serializing_if` (an audit in PR 1, with a test that
  a default page and record write nothing but their keys).
- **Numbers:** a whole number without `.0` (`60`, not `60.0`); readers accept both.
- Keys of maps sorted; line ends `\n`; a final newline.

### 4. References and names

**Finding a device.** Records are grouped by ID, not by place, so the file does not tell where a device sits.
Grouping by structure (`data/devices/=PLANT+CAB1.json`) would read better but break "one change, one place":
moving a device to another cabinet would move its record to another file, and two branches that move different
devices would conflict. Placing a record by its structure at creation and never moving it (speed-neutral, since all
groups are read on open anyway) was also weighed: it reads well at first and then drifts, so a file named `+CAB1`
would hold devices of `+CAB2`. Finding stays easy without either:

- The tag is the second line of each record, after its ID: `grep -rn '"tag": "-K1"' data/devices` finds every
  `-K1` with its file and line, and the lines around it show its structure IDs and part.
- `find_device` (command line and MCP, PR 7) takes a full tag such as `=PLANT+CAB1-K1` and prints the file, the line
  and the record with every ID resolved; `show_file` prints a whole group file resolved the same way.
- Records of one macro or one import were created together, so they sit next to each other in a group file.
- No index of tags is written to the project: it would be derived data (rule 4 of the store) and a merge hot spot.

- **Written form of IDs (decided 2026-12-03):** `"client.counter"`, a JSON string, always with both parts:
  `"0.17"` is object 17 of client 0, `"3.17"` object 17 of client 3. In memory the ID stays the 64-bit number of
  [ADR 0001](../../adr/0001-object-ids.md) (`client × 2⁴⁷ + counter`); the strings exist only in the files and are
  read once on open (not at all from the open cache). Reasons: readable (whose object it is), safe in JavaScript,
  which loses precision above 2⁵³, easy to search (`grep '"3.17"'`). Measured: reading a million records with two IDs
  each took the same time within the noise, a median of 120 to 124 ms over 15 runs with numbers and 124 ms with
  strings (serde_json, release build), and the files were 10 % smaller with strings. Readers of layout 1 numbers keep working through the conversion.
- Objects that people rename (devices, functions, pages, cables, structure identifiers) are referenced by ObjectId
  (plan 2.2's store form). Parts by part number and library items by key, both stable by design; properties by name.
- A record's name or tag is its second line, so `grep '"tag": "-K1"' data/devices` finds it.
- **Resolved view:** a command `show_file` (command line and MCP) prints a project file with every ID followed by the
  name it refers to, for people and agents reading the files.

### 5. Client numbers of working copies (decided 2026-12-03)

Plain git clones have no server to hand out client numbers, and today's answer, a random jump of the counter on every
open (`Project::scatter_ids`, called in `openecraft-session` from `track` and `Session::replace`, in
`cli/src/session.rs` and in the editor's `app/files.rs`), makes IDs long and groups sparse. Instead
([ADR 0001](../../adr/0001-object-ids.md)):

- Each computer picks a random unused client number for the project, one of the 65,536 of the 16-bit client number,
  and records it in a file of its own, `data/clients/<n>.json` (`data/clients/12.json`), mapped to the computer's
  ID, so a reclone on the same computer reuses the number. A project from before this keeps client 0 and registers
  it in `data/clients/0.json`.
- The computer ID is a random ID that OpenECraft creates once in the user's settings folder, not a hardware or
  Windows ID; the display name in the client file is optional.
- The counter of every client starts at 0 and counts up (`"12.0"`, `"12.1"`, …), so IDs stay short; kind blocks take
  aligned blocks of 16 from it. The counter and each kind's open block continue from a record kept on the computer
  outside git, per project and client. IDs of deleted objects are never reused, also after a branch switch.
- **A clash** (two working copies picked the same number before either pushed) is found when a pull or merge brings
  in a `data/clients/<n>.json` with another computer ID. Before merging, the editor, `openecraft-cli` or the merge
  driver gives the local copy a new client number and renumbers its unpushed objects and every reference to them,
  then merges. Objects that were pushed are never renumbered.
- A server join takes the lowest unused client number, so the high random numbers of working copies never fill the
  table (today `Clients::join` takes the highest plus one).
- This replaces `data/next_id.json` and the jump on every open.
- Tests (item [3.28](../phase-3-project-file.md#3-28)): two clones that add objects apart merge without an ID used
  twice; a reclone reuses its number; two clones that picked the same number merge after the local one is
  renumbered, with every reference intact and nothing pushed renumbered; IDs start at 0 and stay short; no ID is
  reused after a branch switch; a command line run continues the open block of a kind.

## Steps (each a pull request: buildable, tested, editor, CLI/MCP and website work as before)

**PR 0 (S). File system layer.** Before PR 1 adds file code: the small interface of
[storage.md](../../architecture/storage.md#storage) (read, write, rename, list with size and time, flush, lock) with
the local disk behind it; `storage/folder.rs`, `store/layout.rs` and the archive call it instead of `std::fs`, and a
conventions test keeps `std::fs` out of the stores. Tests: the conformance suite over the disk and a memory file
system.

**PR 1 (M). Canonical writer.** `storage::canonical` replaces `line` for every split file; the `skip_serializing_if`
audit of `Page`, `SymbolInst`, `Wire`, `DeviceData`, `Cable` and the rest; whole numbers without `.0`; IDs written as
`"client.counter"` strings; the tracking hashes change from SHA-256 to BLAKE3. `LAYOUT` 2;
layout 1 still reads. Tests: same bytes after a second save, a default object writes only its keys, every example
project round-trips, a one-symbol move is a one-line diff.

**PR 2 (M). Engineering and graphics apart.** The reader list of every `Page` field (above), the split in `split` and
`join`, the graphics file only when needed. No change to `Page` in memory. Tests: an edit of a free text changes only
the graphics file, a page without drawn content has no graphics file, analysis of a project equals the analysis with
the graphics files removed.

**PR 3 (M). Grouped records by ID.** `Rule::Group` for `cables` and `harnesses` (already keyed by ID) and the
size limit; the merge driver merges a group file record by record. Tests: path from the ID, a record never changes
file, a large record moves out and back with hysteresis, merges of two branches that change different records of one
group file.

**PR 4 (S). One file per part.** `parts` into `data/parts/<prefix>/<rest>.json`, the file format of the parts library
(3.10), with the [part file names](#part-file-names). Tests: path from the part number, the exact number read back
from the file, each escaped character and reserved name, two numbers that differ only in case in two files, the file
equals the library's file of the same part, merges of two branches that change different parts.

**PR 5 (M). Device maps grouped** (after plan 2.2 PR 5, which keys them by ID). `devices`, `strips`, `plugs`,
`plc_cards` as `Rule::Group`. Done-when 1 and 3 are met here.

**PR 6 (S). Benchmarks and baseline.** The test of `storage/folder/tests.rs` takes its size from the environment
(`OEC_PAGES`, `OEC_DEVICES`) and runs at 500, 2,000 and 5,000 pages with group sizes 1, 16, 64 and 256 and records filled with properties, on Linux and
Windows, on a local disk and a network share (first save, cold and cached open, `git clone`, `git status`, a macro
save); results into
[storage.md](../../architecture/storage.md#speed-of-the-storage-layer). Done-when 4.

**PR 7 (M). File tools.** On the command line and MCP (tools of `cli/src/tools/`, they read files), with help texts
in the catalog (decided 2026-12-03):
- `fmt` rewrites files into the canonical form without changing their meaning (key order, one property per line,
  defaults left out, IDs as strings), for files edited by hand or by an agent.
- `check` reports, with file and line: files that do not parse or do not match their schema (3.21), IDs that are
  malformed or used twice, references to missing objects, client numbers without a client file, a record in the
  wrong file.
- `show_file` prints a file with every ID followed by its name; `find_device` finds a full tag's file and line.
- A pre-commit hook (`openecraft-cli check --staged`, optionally `fmt`) that the editor installs when git is set up
  for a project ([3.29](../phase-3-project-file.md#3-29)) refuses a commit with broken files.

**Conversion.** Every PR that raises `LAYOUT` reads the layout before it and writes the new one with the next save;
the folder raises `FOLDER_LAYOUT` with it so an older build refuses the folder instead of reading it half. `.oec` and
`.oecz` are unaffected (they hold the project, not the split files) except that `.oecz` packs the new split files.

## Order and parallelism

- After 3.24 (3.1 PR 11). PR 0 and the benchmark of PR 6 run first, on today's format and on prototypes of the line format and
  of kind blocks at 500, 2,000 and 5,000 pages; then the client numbers of [section 5](#5-client-numbers-of-working-copies-decided-2026-12-03)
  (item [3.28](../phase-3-project-file.md#3-28)); then PR 1 (every later PR writes through it). PR 2, 3 and 4 in parallel. PR 5 after
  plan 2.2 PR 5. PR 6 after PR 3 (again after PR 5). PR 7 any time after PR 1.
- **With other items:** 3.26 (operation journal) and 3.27 (open cache) build on the file layout of PR 2 and PR 3; 3.3
  (pages on demand) on PR 2. 3.24 (the folder back on JSON files) comes before PR 1: `arch/next` stores the folder
  in `project.oecdb` since 3.1 PR 10. The `.gitattributes` of 3.24 covers `history/**` and `*.jsonl` (no line-end
  conversion) besides the split files.
- **Memory** (with 2.4): pages and record groups are held as `Arc` with copy on write in `Project`, so the project, the
  undo history, the query inputs, snapshots and the writer share them instead of holding four copies; a group file
  maps to one shared group.

## Risks

- **Group files as merge hot spots:** two people adding devices on one branch base append to the same group file.
  New IDs of different clients go to different files (ADR 0001); within one client they merge by record through the
  driver. Without the driver, git may conflict where two records were appended at the same place: the driver is
  set up once per clone, as today.
- **Save cost of a group:** rewriting a group file (about 35 KB at size 16, measured) per change. With the operation
  journal (3.26) a file is written once per fold, not per edit. PR 6 measures it.
- **The engineering and graphics rule drifts:** a check added later reads a graphics field and misses edits. A test
  lists the `Page` fields of each side and fails for a new field that is in neither list.
- **Layout churn:** three layout raises in a row. Land PR 1 to 4 in one train if possible.

## Tests per step

PR 1: byte-stable second save, default objects, examples round trip, one-line diffs. PR 2: graphics-only edits,
no empty graphics file, equal analysis without graphics, the field list test. PR 3 and 4: path from key, stable file,
large records, merges by record. PR 5: done-when 1 and 3 on the examples and the benchmark project. PR 6: the
benchmark at four sizes on both systems. PR 7: `fmt` makes a hand-edited file canonical and is idempotent, `check` finds each kind of error in a fixture, `show_file` names every ID of a page and a group file, `find_device` finds a full tag, the hook refuses a broken commit. Every PR: `cargo test
--workspace`, both clippy lines, glyph and catalog tests, layout upgrade from the version before.

## Open questions for the maintainer

1. ~~Written form of IDs~~: decided 2026-12-03, `"client.counter"` strings ([section 4](#4-references-and-names)).
2. ~~Group size~~: decided 2026-12-03, 16 by default and a project setting per kind ([section 1](#1-grouped-records));
   PR 6 confirms it on Windows and a network share.
3. ~~Folder names~~: decided 2026-12-03, records stay in `data/<kind>/`, so the top of the folder shows the project
   file, pages, data, library, documents and models.
4. ~~Grouping key~~: decided 2026-12-03, kind blocks ([section 1](#grouping-key-open)).
