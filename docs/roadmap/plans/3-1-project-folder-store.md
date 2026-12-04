# Plan 3.1 + 3.2: project folder and `ProjectStore`

Roadmap items [3.1](../phase-3-project-file.md#3-1) (project folder: `.oecproj`, the project as split JSON files saved
through a journal, library items as files, `.oecz`) and [3.2](../phase-3-project-file.md#3-2) (`ProjectStore` with the
memory, folder and archive implementations). Written for a SQLite store; PR 3, 6 and 10 and the Strategy describe that
path as it was built, and PR 11 (3.24) undoes it.
Design: [ADR 0003](../../adr/0003-project-folder-and-store.md), [storage.md](../../architecture/storage.md),
[versions.md](../../architecture/versions.md). Decisions used: 0.3, 0.6 (format 3, forward only), 0.8 (browser = OPFS,
later). Base: branch `feat/object-ids-format-3` (item 2.1), assumed merged first.

**Changed 2026-12-03 by decision [0.18](../decisions.md#d-0-18) ([ADR 0015](../../adr/0015-json-project-store.md),
accepted; [JSON store only](../progress/README.md#json-store-only-decision-018)):** the JSON files are the one store.
PR 1 to 9 stand; PR 10 (the folder on `project.oecdb`) is undone by PR 11, and the
SQLite parts of the target below (`project.oecdb`, `backup.oecdb`, WAL) are replaced by the split files, the operation
journal (3.26) and a daily `.oecz` backup.

## Goal and done-when

- 3.1: a project survives a kill during a save, unchanged and changed, and round-trips through an `.oecz` archive in
  tests. (Before 0.18: "saves on every operation"; saving every operation is now the journal of 3.26.)
- 3.2: the engine reads and writes only through `ProjectStore`, and one test suite runs against every implementation
  (memory, folder, archive). (Before 0.18: against the SQLite implementation.)

## Current state (base: `feat/object-ids-format-3`)

- **No store, no operations.** The project is one in-memory `Project` (`crates/openecraft-core/src/model.rs`: `FORMAT = 3`,
  `BASE_FORMAT = 2`, `Project::from_json` / `to_json`). Undo is snapshot comparison: `History::track`
  (`crates/openecraft-core/src/history.rs`) clones the whole `Project` per change; `Session::commit`
  (`crates/openecraft-session/src/session.rs`) calls it. Operations (item 2.3) do not exist yet.
- **A split format already exists** and is the nearest thing to a store: `crates/openecraft-core/src/storage.rs` (`split`,
  `split_since`, `join`: `pages/<id>.json`, `data/<field>/<x>/<key>.json`, `files/<sha256>.<ext>`, index `*.oecp`) and
  `storage/folder.rs` (`open_tracked`, `save_tracked`, `Tracked`, journal-based atomic multi-file save, detection of
  foreign changes). It writes only changed files, so it is already "diff to units". It has no database, log or snapshots.
- **Save is explicit and file based.** CLI: `cli/src/session.rs` `Session::open` / `save` / `unsaved` / `write_back`
  (`folder::is_index`, else `Project::to_json`). Editor: `openecraft/src/io.rs` `open_project`, `openecraft/src/autosave.rs`
  (app `Store`, IndexedDB in the browser, whole project), `Session::dirty` / `mark_saved` / `Guard` (`session.rs`) drive the
  unsaved prompt. Project server: `project-server/src/store.rs` `Store::{open, save, create}` uses `folder::` directly plus
  a `<name>.state.json`.
- **`.oecz` exists**: `crates/openecraft-core/src/archive.rs` (`archive`, `restore`, `read_project`, `convert`,
  `ARCHIVE_VERSION = 2`, ZIP via `crate::zip`; holds the split files, `manifest.json`, optional PDF). `.oec`
  (`archive::pack` / `unpack`) stays as export and git format.
- **SQLite only in `parts-server`** (`rusqlite` 0.37 `bundled`). `openecraft-core` must stay wasm-clean and UI-free
  (`openecraft/src/conventions/tests.rs` `CORE_RULES`); the wasm clippy line covers `openecraft`, parts manager, website.
- Library items (forms, title blocks, macros, parts used) live inside `Project` fields, not as files.

## Target (summary only; since 0.18)

Folder `Name/` with `Name.oecproj`, `project.json`, `pages/`, `data/`, `library/<standard>/<kind>/*.json`, `documents/`,
`models/`, `journal/`, `history/`, `backup.oecz`, `.cache/`, `output/`, `.lock`; one `ProjectStore` trait with the memory,
folder and archive implementations, and the browser's OPFS later (0.8, 3.14), all through one file system layer. Open
reads the current state from the files and replays at most the unfolded operations of the journal (3.26). Layout:
storage.md. *Before 0.18 the target was `project.oecdb` (SQLite, WAL) and `backup.oecdb`.*

## Strategy (strangler)

Operations (2.3) do not exist, so the store's unit of write is a **changeset of rows**. Today it comes from diffing the
committed `Project` against the last stored one (what `split_since` does); later operations produce it. The first SQLite
schema mirrors the split format (page rows, record rows keyed by field and key, embedded files), so no new model is needed,
and typed columns (2.x, 3.4) arrive later as schema migrations. Every step keeps the split folder, `.oec`, `.oecz` and the
server working until the last PR moves the default.

## Steps (each a pull request: buildable, tested, editor, CLI/MCP and website work as before)

**PR 1. `ProjectStore` trait, memory and split-folder backends** (3.2)
- New module `openecraft-core/src/store.rs` (+ `store/tests.rs`, added to `CORE_RULES`):
  `trait ProjectStore { load() -> Loaded { project, conversion }; commit(&Changeset) -> Result<Revision>; read_page(id);
  put_file / get_file(hash); meta() }`, `Changeset { pages, records, removed, files }`, `Changeset::between(old, new)` built on
  `storage::split_since`.
- `MemoryStore` (also the wasm and website backend) and `FolderStore` wrapping `storage::folder` unchanged.
- Backend-neutral conformance suite as a generic function `suite(make)` in `store/conformance.rs` (round trip,
  commit then reload equality, removals, unknown fields kept, files by hash), run on both backends.
- No caller changes.

**PR 2. Route every caller through the trait** (3.2)
- `cli/src/session.rs` (`open`, `save`, `write_back`), `openecraft/src/io.rs` `open_project`, `project-server/src/store.rs`
  call `ProjectStore` instead of `folder::`. Extend `conventions/tests.rs`: `storage::folder` may be named only inside
  `store`, so "storage logic outside `ProjectStore`" fails CI (the done-when of 3.2).
- Behaviour identical; existing tests (`storage/tests.rs`, CLI session, project-server) prove it.

**PR 3. `openecraft-store-sqlite` crate** (3.2)
- New workspace crate (native only, `rusqlite` bundled at the version of parts-server, added to `[workspace] members`,
  left out of the wasm clippy line; the glyph and catalog tests pick it up). Depends on `openecraft-core` only.
- Schema v1 through `PRAGMA user_version`: `meta`, `pages`, `records(field, key, json)`, `files`, `ops` (recent),
  `snapshots` (empty for now). Rows hold raw JSON text, so unknown fields survive (2.10). WAL, `synchronous=NORMAL`, one
  writer thread fed by a channel: `commit` applies in memory first, the writer commits one transaction per changeset.
- Runs `store::conformance::suite`, plus a reopened-db-equals-project test (`Project` equality as in `storage/tests.rs`).

**PR 4. Project folder and `.oecproj`** (3.1)
- `ProjectFolder::{create, open}` in `openecraft-core/src/store/layout.rs`: `Name.oecproj` (JSON: name, format, project ID
  from 2.1/3.18, ordered standards list), `documents/`, `models/`, `.lock`, `.gitattributes` as today. Embedded files go to
  `documents/` by hash (reuses `storage::EMBEDDED`).
- Import: `.oec`, `.oecp` split folder and `.oecz` become a project folder (`archive::convert` for old formats, backup of the
  original per 0.6). Export to `.oec` keeps working (`archive::pack`).
- `is_project_file` (`projects.rs`) and the file dialogs (`openecraft-ui/src/io.rs`) learn `.oecproj`.

**PR 5. Saving per operation, no Save** (3.1)
- `Session::commit` (`openecraft-session`) hands `Changeset::between(history.committed(), prj)` to the open store. A store
  project reports `dirty() == false` except while a write is queued (`Guard::saving`, `mark_saved` semantics kept). Save
  stays as "flush and finish writes"; Save as = new folder (3.18 adds the new ID).
- CLI and MCP: `write_back` commits per command (already the model); `unsaved` is false for folder projects.
- Editor: `autosave.rs` stays for projects without a folder (browser, scratch) until 3.14.
- The default for new projects switches here, on desktop and server only. Old files still open through PR 4.

**PR 6. Crash test** (3.1)
- A helper example in the sqlite crate runs a commit loop and calls `std::process::abort()` at a marked point. The test
  spawns it, reopens, and asserts the project equals the state before or after the last commit and `PRAGMA integrity_check`
  is `ok`. A kill during a bulk changeset gives all or nothing.

**PR 7. `.oecz` of a project folder** (3.1)
- `ARCHIVE_VERSION` 3: the folder as a ZIP (`.oecproj`, `project.oecdb` made with SQLite online backup, `library/`,
  `documents/`, `models/`; no `history/`, `.cache/`, `output/`, never `.lock`). *Changed 2026-12-03: `history/` is
  project data since 0.18 and goes into the archive by default; exporting without history is an option (3.15).* `archive::restore` / `read_project` keep
  reading versions 1 and 2. Unpack into a new empty folder. Round-trip test: folder, `.oecz`, folder, equal project.

**PR 8. Library items as files** (3.1, mechanism only)
- `library/<standard>/<kind>/<key>.json` writer and reader: temp file plus rename, fixed key order, one value per line, a
  minimal envelope (ID, key, kind, standard, format version, name). The items the project holds today (forms, title blocks,
  plot frames, macros, parts it uses) move out of the database into these files at save and back at load. Hashes and
  revisions are 3.13; the watcher and master libraries are 3.4; the standards folder is `general` plus one folder until
  ADR 0006 work (3.4) lands.

**PR 9. Docs and changelog**: `docs/architecture.md` crate table and `AGENTS.md` (new crate row, build lines, "saved on every
operation"), `CHANGELOG.md`, translated `docs/{de,fr,es}` for user-facing docs, catalog entries for new texts.

**PR 10. The project folder on `project.oecdb`** (3.1; added 2026-12-02)
- PR 4 and 5 store the folder as the split JSON files (`project.json`, `pages/`, `data/`); `openecraft-store-sqlite` has
  no caller. This step makes `project.oecdb` the folder's store on desktop and server, as ADR 0003 says: the folder
  opens a `SqliteStore` for the project rows and keeps `library/`, `documents/` and `models/` as files. The
  `openecraft-core` / wasm split stays: the editor, CLI and project server pick the store; the browser keeps
  `MemoryStore` and its autosave until 3.14.
- A folder of PR 4 to 8 (split files, no database) converts on open, with a backup of the files (0.6); the split files
  stay an export.
- `.oecz` version 3 takes the database as a consistent copy made by the store (SQLite online backup), not the raw file.
- The 3.1 done-when "survives a kill during a save" is then the kill test of PR 6 on the folder's own store; no journal
  over the split files is needed here. The journal for JSON projects is item 3.26 (decision 0.18).
- Tests: create, edit, reopen equal; a split-file folder converts; kill test through the folder; `.oecz` round trip.

**PR 11. The project folder back on its JSON files** (3.24; added 2026-12-02; waits for decision 0.18)
- `ProjectFolder` stores the project as the split files again (`Name.oecproj`, `pages/`, `data/`) through the save
  journal of `storage/folder.rs`; new projects write no database.
- No conversion of `project.oecdb` folders (amended 2026-12-03, [D-R10](../decisions.md#d-r10)): no release wrote
  one. The folder raises `FOLDER_LAYOUT`, so a PR 10 build refuses a folder of PR 11.
- `openecraft-store-sqlite` is deleted: the crate, its member line in the root `Cargo.toml`, its callers in the editor
  and the command line, and its tests.
- The 3.1 done-when "survives a kill during a save" becomes the kill test of the folder's save journal, unchanged and
  changed project (the open note of lane C on PR 6).
- `.oecz` version 3 holds the folder's files; no SQLite copy is needed.
- Tests: create, edit, reopen equal; kill test through the folder; `.oecz` round
  trip; the conformance suite (3.2) over memory, folder and archive.

## Order and parallelism

- PR 1 first. Then PR 2 and PR 3 in parallel (different crates). PR 4 needs 1 and 3. PR 5 needs 2 and 4. PR 6 needs 3.
  PR 7 needs 4. PR 8 needs 4 and runs parallel to 5-7. PR 9 trails. PR 10 needs 4 to 8 and
  comes before 3.2's suite over every store, 3.17 and 3.18, which were to build on the folder's database (PR 11 undoes PR 10, decision 0.18).
- **Other items:** 2.1 (row keys become ObjectIds; before it, record keys as in `split`; PR 1-3 can start now but rebase onto
  format 3 before PR 4). 0.8 / 3.14 (browser backend; here only `MemoryStore` and the existing IndexedDB path). 2.3 (swap the
  changeset source from diffing to operations; no store API change expected). 2.10 (raw JSON rows already carry unknown
  fields). 3.4 / ADR 0006 (standards folders). 3.15, 3.17, 3.18, 3.19 were planned on `ops`, `snapshots` and `backup.oecdb`; since 0.18 they build on the operation journal and the files.
- Unblocks 3.3, 3.10, 3.12, 3.14-3.19 and 2.11.

## Risks

- **Performance:** per-commit `Changeset::between` compares like `History::track` does. Keep it page-scoped and let it take a
  dirty hint, so phase 1.2 (tracked changes) removes the full comparison. The writer thread must never block the UI. Add a
  benchmark with 1.1 (open and commit on a large generated project).
- **File compatibility:** format 3 is still moving in 2.1. The db stores `format` in `meta` and upgrades forward only. Keep
  the `.oec`, `.oecp` and `.oecz` readers; write the old formats only as exports.
- **Merge conflicts:** `Session::commit`, `History`, `autosave.rs`, `cli/src/session.rs`, `project-server/src/store.rs` and
  `archive.rs` are hot spots for 1.2, 1.7 (project-server lock), 1.19 and 1.20 (several windows and projects), 2.1 and 2.3.
  Keep PR 2 and PR 5 small, land them quickly, and announce the files they touch.
- **Platform:** bundled `rusqlite` does not build for `wasm32-unknown-unknown` here, so the sqlite crate stays out of the wasm
  clippy line and out of `openecraft-core`. Projects on a network share: SQLite locking is unreliable, so the host and
  `.lock` rules of ADR 0008 (0.15) apply and are not part of this item.
- The project server keeps its revision and `<name>.state.json` handling; PR 2 wraps it and does not migrate it.

## Tests per step

PR 1: conformance suite on `MemoryStore` and `FolderStore`; `Changeset::between` matches `split_since`. PR 2: existing suites
unchanged plus the convention test for `storage::folder`. PR 3: conformance on SQLite, schema upgrade from version 0, an
unknown-field row round trip. PR 4: create and open a folder, import of `.oec`, `.oecp`, a format 2 fixture and a version 2
`.oecz`. PR 5: a commit writes a transaction (session test counts commits), the dirty flag, a CLI command persists without
`save_project`, undo writes the inverse change. PR 6: the kill test. PR 7: round trip, and version 1 and 2 archives still
read. PR 8: temp plus rename leaves no half file, items reload equal. Every PR: `cargo test --workspace`, both clippy lines,
glyph and catalog tests.

## Open questions for the maintainer

1. May PR 1-3 start before 2.1 merges and rebase later, or should they wait?
2. Is a first schema of raw JSON rows mirroring the split format (proposed) acceptable, with typed columns coming in 2.x and 3.4?
   Moot since [0.18](../decisions.md#d-0-18): there is no SQLite schema.
3. Should the split folder (`.oecp`) stay a supported project format, or become import and export only once PR 5 lands?
   Decided by [0.17](../decisions.md#d-0-17): it stays a writable store with fewer capabilities (item 3.24). Changed by
   [0.18](../decisions.md#d-0-18): the split files are the only store (PR 11).
4. Should the project server keep `<name>.state.json` and its folder storage for now, or move onto `ProjectStore` in PR 2?
5. Until 3.14, should the browser keep the IndexedDB autosave of the whole project (proposed)?
