# Storage

The project folder, its JSON files, library items, hashes and master libraries, tables, backends, backups and the speed of the storage layer.

**In short:** a project is a folder of readable JSON files ([ADR 0015](../adr/0015-json-project-store.md)). It holds a
small project file that people open, the project data split into files per page and groups of records, and the
project's library items and documents as ordinary files. Copying the folder copies the whole project, and git can
diff, merge and review it.

```text
Plant A/
  Plant A.oecproj            the file people open: name, format version, state, the project's ID and the master
                             libraries it uses, in order
  project.json               the index: layout version, page order, small project-wide fields
  pages/                     per page its engineering file (`17.json`: symbols, wires, definition points, one
                             object per line) and, when the page has drawn content, its graphics file
                             (`17.graphics.json`: lines, shapes, free texts, dimensions, pictures)
  data/                      records (devices, cables, terminal strips, …) grouped 16 of a kind per file by a key
                             that follows from the ID; one file per part, in a folder per manufacturer;
                             `clients/<n>.json`, one file per client number; one file per area of the project-wide
                             data
  journal/                   the operation journal: operations not yet folded into the files (not in git)
  revisions/                 revision snapshots: the list of file hashes at each revision and the files that
                             changed, once each by hash
  library/                   the library items the project uses, one folder per standard, one JSON file per item
    general/                   function definitions and items that are the same in every standard
      function-definitions/    one folder per trade
      symbols/
      macros/
        window/  page/  3d/  pre-planning/
      plot-frames/
      plot-styles/             colour-dependent and named plot style tables
      forms/                   one folder per report kind
      title-blocks/
      reports/                 report definitions (section [Reports](queries.md#reports))
      templates/
        pages/  projects/  structures/
      properties/              property definitions, with their formats
      arrangements/            property arrangements shared by several symbols
      tables/                  replacement and lookup tables
      schemes/
        numbering/  cross-references/  checks/  reports/  filters/  structure/  settings/  item-numbers/
        comparison/  import/  export/
      views/                   view definitions: navigators, trees, filters of lists (section [Views](queries.md#views))
      scripts/                 stored command sequences (section [Stored scripts](automation.md#stored-scripts))
      rules/                   rule sets
      dictionaries/
      layers/
      parts/                   one folder per manufacturer
    iec/                       the same folders, holding only what this standard has
    nfpa/
    acme/                      a client's standard
  documents/                 embedded documents: datasheets, PDFs, pictures, DWG pages
  models/                    3D models of the parts, one folder per manufacturer
  output/                    exports made from the project: PDF, DXF, reports; can be deleted
  history/                   the full history: folded operations as JSON lines, one segment per client, editing
                             session and day (UTC); committed to git, like the rest of the project
  backup.oecz                one daily backup of the project (section [Backups and integrity](#backups-and-integrity))
  .cache/                    open cache, results cache and search indexes; can always be deleted and rebuilt
  .session/                  one file per session, the highest number is the host's lease (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share))
  .lock                      held, with an exclusive lock of the operating system, by the program that writes the
                             project on a local disk (on a share the `.session/` lease is the only guard); a second program joins it as a client (section [Several programs on one computer](collaboration.md#several-programs-on-one-computer))
  .save/                     saves staged by the host of a shared session, per session number
  .gitignore                 `journal/`, `.cache/`, `.session/`, `.save/`, `.lock`, `output/`, `backup.oecz`
  .gitattributes             no line-end conversion of any project file (`history/**` and `*.jsonl` included, so the
                             hash chain of the history holds) and the merge driver for `project.json`, `pages/`, `data/`
```

Pictures and models that belong to one library item sit in a folder of the same name beside its JSON file.

The same folder serves local projects, server projects, client copies and archives. For sending by email, a project
is packed into one archive file (`.oecz`) and unpacked again; the archive holds `history/` unless it is exported
without history (3.15).

**The project file** ([EPLAN's link file](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-041](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-042](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)). Its benefits are kept here:

- It is the one item people double-click, with a file type and icon of its own, so a project looks like one file in
  the file manager and in file dialogs.
- It marks the folder as a project, so tools and searches find projects without reading their data.
- It holds what can be shown without opening the project: name, format version, state (open, read-only, archived).

It sits inside the folder, so copying the folder can never separate the project file from its data.

**One readable JSON file per item.** Every reusable item is a file of its own in the folder of its standard and
its kind, written as readable JSON. Every standard folder can hold every kind:

| Folder | One file per |
| --- | --- |
| `function-definitions/` | Function definition: category, connection points, identifying letter, default properties |
| `symbols/` | Symbol, with its graphics, connection points, variants and property arrangements |
| `macros/` | Window, page, 3D or pre-planning macro, with its value sets and representation types |
| `plot-frames/` | Plot frame |
| `plot-styles/` | Plot style table, colour-dependent or named (section [Layers and plot styles](drawing-output.md#layers-and-plot-styles)) |
| `forms/` | Report form |
| `title-blocks/` | Title block |
| `reports/` | Report definition |
| `templates/` | Page, project or structure template |
| `properties/` | Property definition, including its format for a block property |
| `arrangements/` | Property arrangement shared by several symbols |
| `tables/` | Replacement or lookup table |
| `schemes/` | Scheme: numbering, cross references, checks, reports, filters, structure, settings, item numbers, comparison, import, export |
| `views/` | View definition (navigator, tree, list filter, property overview) |
| `scripts/` | Stored script: a command sequence run as one batch |
| `rules/` | Rule set |
| `dictionaries/` | Translation dictionary |
| `layers/` | Layer definition: colour, line type, line weight, text style, plot style |
| `parts/` | Part, with its technical, commercial and mounting data |

- Every file has the same envelope: hidden ID, key (the item number, or the name of a macro), kind, standard,
  format version, displayed name and content. Keys are written in a fixed order with one value per line, so a change
  shows as a small diff in git.
- No hash, revision or changed date in the item file (decided 2026-12-03): two branches that edit an item in
  parallel would always conflict on those lines, and GitHub's merge button does not run the merge driver. The hash
  is computed from the content (and kept in the open cache); the revisions, with their previous hash, date and
  author, are entries of the history of the folder that holds the item (`history/`).
- Pictures and 3D models an item needs are files beside it, referred to by name and hash.
- Users can look into the folder, copy items from other projects into it, or replace items in bulk, for example
  every plot frame at once.
- The engine watches the folder. A new or changed file is validated and applied as an operation, so it is logged and
  can be undone, and the user sees a list of what changed. A file that is not valid is reported and not applied.
  File notifications are unreliable on network shares, so the engine also compares the hashes of the files when a
  project opens, every few minutes and on request.
- In a shared session only the host writes the files; the others change items through operations, which the host
  writes.
- **Master libraries.** A company keeps its standards in master libraries: folders of the same layout anywhere, on
  a share, in git or on the parts server, one folder per standard. A project's list of standards names where each
  one comes from, and the project keeps a copy of each item it uses, so it opens and works without them.
- **Updating from them is the project's choice:** per library or per item, an item can follow the master (updates
  are offered with a diff, or applied automatically), stay pinned at its revision, or be changed in the project and
  sent back to the master.
- Library JSON files are always written to a temporary file first and then renamed over the old one, so a file is
  never left half written.

**Documents and models** are ordinary files with readable names. The project's records refer to each by its hidden ID.

**In the browser** the project folder lives in the browser's private file system (OPFS). It is opened from and saved
to a `.oecz` archive, or, in browsers that allow it, a folder on the computer. The first tab that opens a project is
its host and writes it; a second tab joins that tab as a client, as a guest joins a shared session, and takes over
when the host tab closes.

**One file system layer.** The stores, the operation journal and the caches reach files only through a small file
system interface (read, write, rename, list with size and time, flush, lock), with one implementation per platform:
the local disk on desktops and servers, OPFS through a worker in the browser, and later the app storage and document
providers of tablets and phones, which hand out handles rather than paths. Nothing else in the engine calls the
operating system's file functions.

**Hash and date together.** The hash says whether two copies differ. Every hash of the project is BLAKE3: library
items, `journal/folded.json`, the open cache, snapshots and the tracking of the split files (SHA-256 on `arch/next`
today, changed with plan 3.25 PR 1). The item's history and its date say
which copy is newer, so an older version is never taken over a newer one.

- Every library item, document, model and cached result records the hash of its content.
- Every change of a library item is a history entry with the new hash, the hash of the revision it was made from
  (previous hash), the date and the author. The date comes from that entry; the file system's date is not used,
  because copying can keep it, change it or set it back.
- Comparing the project's copy with a library copy:

| Case | Result |
| --- | --- |
| Same hash | Same item; nothing to do |
| The project's hash is in the library copy's history | The library copy is newer; the update is offered with a diff |
| The library copy's hash is in the project's history | The project's copy is newer; nothing is taken, and the project's copy can be sent back to the library |
| Neither hash is in the other's history | Both were changed. The diff is shown with both dates, the newer date is proposed, and the user decides |
| No history, for example an item from outside | The date of the last git commit of the file, or else of the file, is proposed, with a warning, and the user decides |

- Hashing is fast enough to check every file on open: BLAKE3 reads several gigabytes per second, so a library of
  thousands of items takes milliseconds.
- A cached result is valid only while the hashes of its inputs match.

**Files.** The project data is split so that a change touches few files and shows as a small diff, and the files
of a project depend only on its content: saving an unchanged project changes nothing. Connections have no file: they
are generated, and their user data sits on definition points of the page ([domain-model.md](domain-model.md#connections-and-definition-points)).

| Part | Design |
| --- | --- |
| Pages | Engineering file `pages/<id>.json` (`pages/0.17.json`): the page's own properties, then its symbols, wires, definition points, structure and macro boxes, one property per line; everything a check, report or connection reads. Graphics file `pages/<id>.graphics.json`, only when the page has any: lines, shapes, free texts, dimensions, pictures |
| Records | Grouped 16 of a kind per file by default (a project setting per kind: 1, 16, 64 or 256), by kind blocks: aligned blocks of IDs reserved for the kind from the client's counter ([plan 3.25](../roadmap/plans/3-25-readable-files.md#grouping-key-open)); a file is named by its range (`data/devices/0.0-15.json`) and is a JSON object keyed by ID, one property per line. A record changes file only by the size rule (one above 64 KB gets a file of its own, named by its ID, and goes back below 48 KB) or a relayout of its kind. Parts have one file each, `data/parts/<prefix>/<rest of the number>.json`, the same file as in the parts library: the part number is written exactly in the file, and the file name is only a safe form of it |
| Project-wide data | One file per area (`data/<area>.json`): settings, numbering, forms in use |
| Properties | A JSON object per object, keyed by property ID, in a fixed order; empty means not set, so inherited values still apply |
| Multilingual values | A small JSON object per value, one entry per language |
| Large values | Long texts and notes as values of their own lines; embedded files in `documents/` by hash |
| Order | Lists keep their order in an `order.json` beside the records, so adding a record does not rewrite the others |

**One property per line, not one file per object.** Every property of a record, a page and each symbol or wire on
it is one line in a fixed key order, defaults left out; points stay inline (`[120, 80]`), a list of points has one
point per line, and length never changes the layout. Moving a symbol or renaming a device is a one-line diff and the merge
driver (`merge_project_file`) merges two branches by line and record. Splitting further, a file per symbol or per
device, would give the same diffs with hundreds of thousands of files in a large project, and git, sync tools and an open
without the cache would handle them all: a 2,000-page project with 80,000 devices is 84,000 files with one file per record and about 7,000 with
groups of 16. Files are written to a temporary file and renamed, through the save journal, so a save is all or nothing.
Plan [3.25](../roadmap/plans/3-25-readable-files.md) builds this form.

**Every object is keyed by a hidden ID.** No user-facing value is ever a key or a reference. In the files an ID is
written `"client.counter"` (`"3.17"`: object 17 of client 3); in memory it is a 64-bit number ([ADR 0001](../adr/0001-object-ids.md)).

- Every object has a hidden ID: objects, geometry, connectivity, links, operations, snapshots, library items,
  documents and models. A record's file follows from its ID (its group's range, or the ID itself for a large record).
- Objects refer to each other only by these IDs. A function points to its device by the device's ID; a definition
  point points to its line, or for an unplaced connection to its two connection points, by their IDs.
- Device tags, page numbers, terminal numbers and other names are stored as properties. Renaming one changes a
  value, never a key or a file name, so no other object changes.
- Exports and interchange files keep the IDs, so an export can be imported again without breaking references.

**Backends**

- A small `ProjectStore` interface over the files: the project folder, the single `.oec` file, the `.oecz` archive
  and memory (tests, the website). They hold the same project and convert both ways, keeping their IDs.
- Features that look like a database's (history, revisions and comparisons, branches, queries on large projects)
  are built on the files, the operation journal and in-memory indexes; the rest of the engine knows no backend.
- One test suite runs on every backend. A database backend can be added behind the same interface if a measured need
  appears; none is planned. SQLite may serve only as a rebuildable index in `.cache/`.

## Interchange

- `.oec` (one file) and `.oecz` (an archive) hold the same project as the folder and convert both ways.
- A project folder can live on a network share. Only one app ever writes its files there, the host of the session
  (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share)), because file
  locks are unreliable when several computers write to a share.
- A folder synchronised by a cloud service (OneDrive, Dropbox, Google Drive) serves one user at a time: the service
  copies files late and cannot create a session file exclusively, so two computers could each host and the service
  would make conflict copies. The editor recognises such a folder, warns, and offers the project server or git for
  a team.

Resolves [AG-22](coverage.md#ag-22-exchange-foreign-ids-import-mapping-external-editing-export-profiles).

Importers and exporters are plugins ([automation.md](automation.md#extension-points)); what follows is what the
engine gives them so that every format behaves alike.

**Foreign keys.** Records of the kind `foreign_keys` hold (object ID, system, foreign ID), unique on (system, foreign ID).
A system is a name such as a PLC exchange format, an automation markup language, a spreadsheet round trip or a
customer's ERP. A foreign key is data of the project: it is set by an operation, so it is logged, undone and shared,
and an object can have one per system.

**Import.** An importer reads a file and produces **proposed operations**, never writes:

1. *Match.* Each record is matched to an existing object first by foreign key, then by the key of the **import
   scheme** for its kind (a format expression such as the device tag, as for unrelated projects in
   [queries.md](queries.md#comparison)), else it is new. Ambiguous matches are listed, not guessed.
2. *Map.* The scheme's **field assignment** maps columns or elements of the file to property IDs, with a conversion
   expression and a status per field (found, missing, ignored) ([E-16-176](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/16-panel-layout.md),
   [E-18-111](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/18-preplanning.md)). The **import rules** of the scheme say what to do with an empty
   value (keep the filled one), an object in the project and not in the file (leave, mark, delete) and which
   property is the key ([E-10-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/10-plc-bus.md), [E-16-177](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/16-panel-layout.md),
   [E-13-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md), [E-13-088](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md)).
3. *Preview.* The result is a diff of operations (added, changed, deleted, with old and new values) shown for
   acceptance; accepting applies it as one batch and one undo step, with validation in `report` mode
   ([properties.md](properties.md#validation-and-protection)). A rejected row changes nothing.
4. *Record.* New objects get their foreign key for the system.

**External editing** ([E-21-001](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-21-011](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md))
is an export with the object IDs as foreign keys of the system `openecraft`, followed by an import by that key: no
scheme key is needed, and a row whose object was deleted meanwhile is reported.

**Export profile.** One scheme per target (`schemes/export`): the exporter, the object set, columns or fields as
formats, the languages ([properties.md](properties.md#translation)), the characters the target accepts and which
foreign-key system to write. Profiles cover labels and signs, manufacturing and production files and the exchange
formats ([E-21-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-26-057](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/26-manufacturing.md),
[E-26-062](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/26-manufacturing.md)); the exporter only takes the profile as parameters. Shipped
profiles are library items that can be copied and changed.

**Open question 7** (which exports keep the IDs) is decided as follows. OpenECraft's own formats keep the IDs. An
interchange format that has a place for a globally unique identifier ([E-10-062](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/10-plc-bus.md))
gets one **derived from the project ID and the object ID** (a name-based UUID), so nothing is stored and the same
object always gets the same GUID; the import maps it back by the system `openecraft`. Formats without such a place
get no ID and are matched by scheme key. `open-questions.md` item 7 can be closed with this.

Pictures, documents and master data of a format that are not project data (an archive of the data portal, a
catalog file) are read by importers into library items or parts, not into the project's objects
([E-21-080](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-13-088](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md)).

## Settings and maintenance

Resolves [AG-24](coverage.md#ag-24-settings-levels-and-project-maintenance).

**Levels.** A setting is a property with a definition, so the override levels of
[properties.md](properties.md#property-definitions) apply: program default, company (a master library's
`schemes/settings` item), workstation, user and project. The **project's settings are properties of the project
record**, stored with the project and shared in a session; the other levels are files outside the project (the user's
and the workstation's profile, the master library), never part of it. A setting shows the level it comes from and
can be reset to the level above ([E-01-010](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).

- **Schemes.** A settings scheme is a `schemes/settings` item holding values for a set of settings; applying one is a
  batch that sets those properties. Comparison schemes for settings ([queries.md](queries.md#comparison)) read the
  same properties.
- **Export and import of settings** write and read a scheme item for the chosen levels and areas, including the
  user-level areas that are not properties (property configuration, dialog memory, layouts of panes) as items of
  their own kinds ([E-01-016](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-192](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).

**Maintenance commands.** Each is a command of a built-in plugin, shown in the editor, the command line and MCP, and
is either an operation (undoable) or a job (not undoable, with a backup first, and recorded in the history as a
maintenance entry).

| Command | Kind | What it does |
| --- | --- | --- |
| Compress project | Batch of operations | Removes what a scheme names: unplaced functions and connections, unused data, completed-planning data, optionally limited by a filter of the structure ([E-01-110](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-111](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)); previewed as a list |
| Remove unused library items | Batch | Removes items nothing refers to, found through the index of links |
| Remove resolved state | Batch | Drops finding states and counters whose findings or scopes no longer exist ([queries.md](queries.md#checks)) |
| Reorganise | Job | Folds the operation journal into the files, rewrites every file in the current layout, removes files nothing refers to and rebuilds the caches; the integrity check runs after ([E-01-112](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |
| Synchronise from a master or another project | Batch | Offers layers, property definitions, arrangements, check schemes, report templates and settings from a source with the diff of the hash and date rules above; the same mechanism as updating a library ([E-01-120](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-121](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |
| Collect referenced files | Batch | Copies documents and pictures referenced by path into `documents/`, so a backup or archive holds them ([E-01-132](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |

Compress never touches what the checks or a released revision need; it refuses and lists the objects instead.

## Backups and integrity

**Can a project be damaged?** A half-finished write cannot damage it. Every operation is appended to the operation
journal at once; the files are written through the save journal (changed files beside the old ones, a journal that
names them, then the renames), so after a crash or power cut the project is as it was before the save or after it,
and the operation journal replays what was not folded yet. For a power cut this needs the order of a durable fold:
the new files and the save journal are flushed to the disk before the renames, and the folder after them, before
any journal line is dropped (plan [3.26](../roadmap/plans/3-26-operation-journal.md#folding); `arch/next` flushes
nothing yet, so today only a crash of the app is covered). Library files are written to a temporary file and
renamed. What can still damage a project is outside the software: a failing disk, a share that reports a write as
done before it is, a bad text merge, or a project copied while it is open. Against these:

- **Integrity check on open:** the hashes of the files against the index, a parse of every file read, and the
  checks of `check_project_data` (IDs used twice, references to missing objects); a full check can be run by hand.
- **After a git merge** a file that git merged as text, with both versions in it, is named on open, and
  `check_project_data --repair` renumbers IDs used twice.
- **One daily backup:** once a day while the project is edited, `backup.oecz` is replaced by a fresh archive of the
  project, written from memory while people keep working. Only this one backup is kept in the project folder;
  keeping older copies is left to git or to the storage the project sits on.
- **Before an upgrade** the backup is refreshed, and it is then not replaced for seven days, so the state before the
  upgrade stays at hand.
- **Repair:** a damaged file is restored from the backup and the operations made since are replayed from the
  operation journal and `history/`, so at most the last moment of work is lost.
- **Copying safely:** copying or archiving a project from the app first folds the journal; the `.lock` file warns
  when a project is copied while it is open.
- **Write errors:** when the journal cannot be written (disk full, a lost share or USB drive), the editor keeps the
  operations in memory, turns read-only with a banner that says why, and writes them as soon as it can; a fold that
  fails, or a rename refused because another program holds the file (antivirus, search indexer, sync tools on
  Windows), is retried with backoff. Nothing confirmed is dropped.

## Speed of the storage layer

Measured on the synthetic project of `storage/folder/tests.rs` (`large_project_timings`, release, 4 cores, Linux
container on ext4), with today's split format (one file per record, single-line files). Ranges are the lowest and
highest of 2 to 3 runs on 2026-12-02 and 2026-12-03; the container's disk is noisy, so take them as orders of
magnitude, not budgets:

| Project | Files | First save | Save, one page changed | Save, one device changed | Save, nothing changed | Open split / single `.oec` | Netlist | Full analysis |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 500 pages, 20,000 devices | 22,561 | 0.7–2.5 s | 99–141 ms | 191–295 ms | 104–114 ms | 1.3–1.9 s / 0.45–0.66 s | 10–11 ms | 0.35–0.6 s |
| 2,000 pages, 80,000 devices | 84,065 | 7–28 s | 471–546 ms | 871–1,113 ms | 415–538 ms | 2.3–6.5 s / 0.64–0.72 s | 45–74 ms | 6.1–6.3 s |

- A save still compares the whole project to find what changed, so even a save with nothing changed grows with the
  project; the operation journal (3.26) and grouped files (3.25) make it depend only on what changed.
- Opening reads every file: the split files cost about 20 to 70 µs each over the single file at 2,000 pages.
- Full analysis is the steepest curve (4 times the pages, about 10 times the time, and the cache of a one-page change
  barely helps): incremental analysis (2.4) matters more for speed than anything in storage.
- Every file takes at least one 4 KB block: 80,000 device files of 95 bytes each used 315 MB on disk for 7.4 MB of
  data; the same records in 79 group files used 7.7 MB (measured 2026-12-03).
- The synthetic pages are light (57 MB of JSON at 2,000 pages against 49 MB at 500), so real projects will be slower
  to analyse and save. Plan 3.25 PR 6 repeats the measurements at 500, 2,000 and 5,000 pages.

| Decision | Why |
| --- | --- |
| Operation journal | An operation is applied in memory first, so the screen shows it at once; a writer thread appends it to the journal within milliseconds. The UI never waits for the disk |
| Batched folds | The changed files are written after 2 s without an edit, at most every 10 s, and at once on Save, close, a branch switch and before a commit, all in one save; a burst of edits writes each file once |
| Only changed files | The writer knows which pages and records an operation touched, so a save writes those files and compares nothing else |
| Bulk operations in one save | Inserting a macro or renaming a thousand devices is one journal entry and one save |
| Open cache | `.cache/open.bin` holds a binary image of the model, checked against the size and change time of each file from the folder listing (no file is read when they match) and the hash of any file whose size or time changed; changed files are read in parallel and the cache is updated. A file whose change time is within the file system's time resolution of the moment the cache was written (2 s on FAT and some shares) is hashed anyway, as git does, so an edit of the same size right after the cache was written is not missed |
| Results cache | The same cache layer as the open cache, with the same staleness check: per-page results (the page's scan, its index entries, the findings of local checks) keyed by the BLAKE3 hashes of every input the query read (the page's engineering file and the records, parts, library items and standards it looked up, as the incremental queries record them), the engine version and the language, in `.cache/results/`; a reopen recomputes only changed pages, and project-wide results are rebuilt from the cached per-page ones |
| Indexes at open | The in-memory indexes the engine needs are named and kept in the open cache with the model, so an open does not scan every record: links back to their source, objects made by a generator, finding states by key, library keys, and the last change of each object and page (revision, author, time), derived from `history/` and the journal rather than stored in the files |
| Pages on demand | Opening reads the index, the records and the engineering file of every page (analysis needs them, from the open cache when valid); a page's graphics file is read when the page is shown or exported. On tablets and phones this is required, not only faster: memory, not time, is the limit there |
| Shared pages | Pages and record groups are shared, not copied (`Arc` with copy on write), between the project, the undo history, the inputs of the queries, snapshots and the writer, so a page is held once in memory and a snapshot costs no copy |
| Compact memory model | Objects sit in arrays indexed through their ID; property IDs are small integers; numbers are stored in SI units; repeated texts are stored once |
| Navigation indexes in memory | Device to functions, connection point to target, page to objects, cable to cores. Each operation updates them, so a path step is a lookup, not a search |
| Browser | The same files in the browser's private file system (OPFS), written by a worker through the file system layer; one tab hosts, others join it |

**Objects with hundreds of properties.** A placed function may have 600 to 1,000 properties. It stays fast because:

- A property that is not set is not written.
- Inherited values (from device, containing region, part, symbol, page or default) are resolved when read.
- Computed values live in the results cache.
- Files are decoded once into the in-memory model, so an edit is one update in memory and one journal line.
- Children are objects of their own, not arrays inside a line; geometry is separate; CI warns when a value exceeds its size budget.
