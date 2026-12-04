# ADR 0015: JSON files are the one project store

| | |
| --- | --- |
| **Status** | Accepted 2026-12-03 (proposed 2026-12-02); no SQLite project store is built ([JSON store only](../roadmap/progress/README.md#json-store-only-decision-018)) |
| **Roadmap item** | [0.18](../roadmap/phase-0-decisions.md#0-18) |

## Context

[ADR 0003](0003-project-folder-and-store.md) made a SQLite database (`project.oecdb`) the working format;
[ADR 0014](0014-store-capabilities.md) kept JSON as a second store with fewer capabilities. On
[nilres/OpenECraft#362](https://github.com/nilres/OpenECraft/issues/362) the maintainer insisted on keeping the JSON
formats, and a contributor whose company keeps its electrical projects in git said a database is "exactly what we've
been trying to get rid of". Two stores mean every feature is either built twice or missing on one of them.

What a database would add was checked against the code (upstream `984c1f4`, 2026-12-02):

- **Connections are derived, never stored.** A wire is drawn geometry on its page; `Analysis` builds the netlist,
  connections, wiring and reports in memory. Storage has no effect on their speed.
- **Measured** on the 500-page, 20,000-device project of `storage/folder/tests.rs` (release build, 4 cores, 2 to 3
  runs, [storage.md](../architecture/storage.md#speed-of-the-storage-layer)): the full netlist builds in 10 to 11 ms
  and a full analysis in 0.35 to 0.6 s; a split project saves one changed page in 99 to 141 ms and one changed
  device in 191 to 295 ms, writing only that file; it opens in 1.3 to 1.9 s (22,561 files) against 0.45 to 0.66 s
  for the single `.oec` file.
- **Nothing a database offers is impossible with files.** Every database feature on the roadmap has a file-based
  equivalent (table below). The cost is building some of it ourselves, mainly the operation journal and an open
  cache.

## Decision

- **One store: JSON files.** The project folder of ADR 0003 holds the project as split JSON files: `Name.oecproj`,
  `pages/`, `data/`, beside `library/`, `documents/` and `models/` as before. `.oec` (one file) and `.oecz` (an
  archive) are the same project in one file. There is no SQLite project store.
- **Readable diffs.** Records are keyed and named by ObjectId ([ADR 0001](0001-object-ids.md)), not by tag, so a
  rename changes one value; IDs are written `"client.counter"` (`"3.17"`). Every file is written in one canonical form: one property per line everywhere, symbols and
  wires included, points inline (`[120, 80]`) and a list of points one point per line, a fixed key order and
  defaults left out; length never changes the layout. A change is a one-line diff and the merge driver merges by
  line and record. Dense numeric data such as meshes stays in native files.
- **Few files.** Records are grouped 16 of a kind to a file by default, by kind blocks: a block of IDs reserved for the kind
  from the client's counter (`data/devices/0.0-15.json`; groups per client number; a project setting per kind of
  1, 16, 64 or 256), a record above 64 KB alone until it shrinks below 48 KB; parts one file each, the part number
  written exactly in the file and the file name a safe form of it; a page is two files, its engineering content (`pages/<id>.json`: symbols,
  wires, definition points, everything a check, report or connection reads) and, only when it has any, its drawn
  content (`pages/<id>.graphics.json`). A 2,000-page project with 80,000 devices has about 7,000 files instead of
  84,000 (2,000 page files and 5,000 device files). Objects are not split into files of their own: lines already give per-object diffs and merges. Plan
  [3.25](../roadmap/plans/3-25-readable-files.md).
- **Operations are journalled at once and folded into the files later.** An operation is applied in memory
  ([ADR 0002](0002-operations-write-path.md)) and appended within milliseconds by a writer thread to the operation
  journal (`journal/`, JSON lines, handed to the operating system per transaction and flushed to disk at every fold
  and at least once a second; a host or server flushes before confirming). The changed files are written in batches
  (after 2 s without an edit, at most every 10 s, and at once on Save, close, a branch switch and before a commit),
  never over a file someone else changed, all together through the existing multi-file save journal, which also
  records the number of the last folded operation and the hashes of the files. The new files and the save journal
  reach the disk before the renames, and the folder after them. A crash of the app loses nothing, a power cut at
  most about a second: the next open replays the operations after that number if the files still match those
  hashes, and otherwise merges or asks. The journal's sequence number is the writer's own and never restarts;
  each line names its client, editing session and format version. Operations hold final values, and a line whose
  sequence number is at or below the last applied one for its writer is skipped, so a replay is idempotent (a check
  of the target's value alone would be wrong for a value changed A to B and back to A; amended 2026-12-03); a torn last line is
  ignored; folded operations move to `history/`, so the journal stays small. When the journal cannot be written,
  the editor keeps the operations in memory and turns read-only until it can.
- **Git sees only the project.** The folder's `.gitignore` lists `journal/`, `.cache/`, `.session/`, `.save/`, `.lock`,
  `output/` and `backup.oecz`; its `.gitattributes` turns off line-end conversion for every project file,
  `history/` included, so the hash chain of the history survives a checkout on Windows. The history is part of the project (decided 2026-12-03): `history/` is committed, in
  plain JSON lines that git compresses, one segment per client, editing session and day, so two branches never append
  to the same file. It holds deleted content and author names: exports without history and a clean-up command
  (3.15) remove them where a project is handed on.
- **One writer.** In every mode exactly one engine writes the files: the app alone, the host of a shared session
  ([ADR 0008](0008-network-share-collaboration.md)) or the server. Two programs on one computer (the editor and an
  agent, two browser tabs) follow the same rule: the first is the host, the next joins it as a client. Co-authoring and object locks
  ([ADR 0016](0016-object-locks.md)) live in that engine, not in the files.
- **Database features, built on files:**

| Feature | How |
| --- | --- |
| Crash safety | Operation journal plus the save journal over the files of one save |
| Full history, audit, undo across sessions | Folded operations move to `history/` (committed to git), one segment per client, session and day (the command line and MCP: per client, day and branch), each naming the hashes of the segments it follows |
| Revisions and comparisons | A snapshot is the list of file hashes at the revision; unchanged files are shared, changed ones kept once by hash |
| Fast open | `.cache/open.bin`, a binary image of the model checked against the size and change time of each file (from the folder listing) and the hash of any file whose size or time changed or is too close to the cache's own time to trust, plus pages loaded on demand |
| Queries and search | In-memory indexes; search across projects through a rebuildable index in `.cache/` |
| Integrity | BLAKE3 hashes and a JSON check on open, `check_project_data`, and a daily `.oecz` backup |
| Branches | Git branches with the merge driver; in-editor branches as an operation journal applied to a copy |
| Browser | The same files in the browser's private file system (OPFS), through the same file system layer as every platform; IndexedDB where OPFS is missing; one tab hosts, others join it |

- **`ProjectStore` stays** (memory, folder, archive), so a database store can still be added behind it if a measured
  need appears; Postgres is not planned. SQLite may serve as a rebuildable cache or index in `.cache/`, never as the
  source of truth. The parts server keeps its own SQLite storage.
- **`openecraft-store-sqlite`** is deleted (amended 2026-12-03, [D-R10](../roadmap/decisions.md#d-r10)): no release
  wrote `project.oecdb`, so there is nothing to convert.

- **Store-neutral engine.** Everything above `ProjectStore` stays independent of the files: operations on objects
  keyed by ObjectId, no file paths outside the stores and no file access outside one small file system layer with
  an implementation per platform (disk, OPFS, later the app storage of tablets and phones), one conformance suite over every store (memory, folder,
  archive, the browser's).

## Consequences

- Positive: one store to build, test and document; projects stay readable, diffable and reviewable in git,
  GitHub Desktop and pull requests; AI agents and scripts read them without a database driver; it is the format the
  maintainer and the contributors asked for.
- Positive: no per-operation save cost on the UI thread; the journal makes every operation durable at once.
- Negative: the operation journal, the open cache and pages on demand are ours to build and test.
- Negative: opening a very large project reads many files; the open cache and pages on demand must meet the budget of
  [speed.md](../architecture/speed.md) (5,000 pages under 1 s) in the benchmark of item [0.12](../roadmap/phase-0-decisions.md#0-12).
- Rules out: SQLite or Postgres as the store of record; storing derived data (connections, netlists, report tables)
  in the project files.

## Alternatives considered

- **SQLite as the default, JSON beside it (ADR 0014).** Two stores, features built twice or missing on one side.
- **SQLite only (ADR 0003).** Fast open and per-operation commits for free, but projects leave git, which the
  maintainer and the contributors refused.
- **One file per object (each symbol and wire its own file).** Per-object diffs, but a 500-page project would hold
  hundreds of thousands of files and open far slower, above all on Windows; one object per line gives the same diffs.
- **Single-line JSON files (today's split format).** Smallest files, but a one-symbol change shows as a changed page
  in GitHub Desktop and pull requests.
- **One file per record (today's split format).** A record never shares a file, but 80,000 devices are 80,000 files,
  which make git, sync tools, virus scanners and opening without the cache slow (6 times the `git clone` of groups
  of 16, measured); groups by ID range keep the path stable with 16 times fewer files. It stays available as group
  size 1.

## Links

- [storage.md#storage](../architecture/storage.md#storage), [storage.md#backups-and-integrity](../architecture/storage.md#backups-and-integrity),
  [operations.md](../architecture/operations.md#operations-and-history)
- [Roadmap 0.18](../roadmap/phase-0-decisions.md#0-18), items [3.24](../roadmap/phase-3-project-file.md#3-24) to
  [3.27](../roadmap/phase-3-project-file.md#3-27)
- Supersedes [ADR 0014](0014-store-capabilities.md) and the database parts of [ADR 0003](0003-project-folder-and-store.md)
