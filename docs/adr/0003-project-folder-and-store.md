# ADR 0003: Project folder, `.oecdb` database and `ProjectStore`

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30; the database parts superseded 2026-12-03 by [0015](0015-json-project-store.md) |
| **Roadmap item** | [0.3](../roadmap/phase-0-decisions.md#0-3) |

## Context

A project today is one JSON document (`serde_json`, see `crates/openecraft-core/src/project_templates.rs` and
`projects.rs`) that is loaded whole and saved on a command. A crash loses the work since the last save, opening reads
and parses everything, and unknown fields are dropped on save. Library items (symbols, parts, forms) are inside the
project document or built in. Only `openecraft-parts-server` uses SQLite (`rusqlite`, bundled).

## Decision

A project is a folder. The pieces are in [storage.md](../architecture/storage.md#storage):

- `Name.oecproj`: the file people open (name, format version, project ID, ordered list of standards).
- `project.oecdb`: a SQLite database with the objects, recent operations and revision snapshots. Every operation is
  written in its own transaction when it is made; there is no Save command. The current state is stored, so opening never
  replays the log.
- `library/`: the library items the project uses, one JSON file each, one folder per standard
  ([ADR 0006](0006-standards-as-library-items.md)); `documents/`, `models/`, `history/` (compressed operation segments; plain JSON lines since [ADR 0015](0015-json-project-store.md)),
  `backup.oecdb`, `.cache/` (can be deleted) and `output/`.
- `ProjectStore` is the one storage trait the engine uses: SQLite on desktop and server, the browser backend chosen by
  item 0.8, Postgres later and only if an enterprise needs it. Nothing above the trait knows the backend.
- A project travels by email as one `.oecz` archive.

## Consequences

- Positive: crash safe, fast to open, no whole-file rewrite, the project can be copied, backed up and diffed as a folder,
  library items are readable in git, and the same folder serves local, server and archived projects.
- Positive: unknown data is carried, not dropped, because tables are not re-serialised from a struct.
- Negative: SQLite in WASM needs a browser storage decision (0.8); a project is no longer one file for a file manager
  (the `.oecproj` file stands in for it).
- Negative: a migration from the JSON file, kept as an import and export format.
- Rules out: a single project document as the primary store and storage logic outside `ProjectStore`.

## Alternatives considered

- **Keep one JSON file, save faster.** Smallest change, but crash loss, slow open and no partial writes remain.
- **One SQLite file holding library items too.** One file to move, but items are no longer readable or reviewable.
- **Embedded key-value store (sled, redb).** Fewer features than SQL for queries and tools; SQLite files are readable
  everywhere.

## Review 2026-12-02

The maintainer and a contributor asked on [nilres/OpenECraft#362](https://github.com/nilres/OpenECraft/issues/362)
to keep the JSON formats for small projects and for teams that keep projects in git. This ADR stands: `project.oecdb`
is the working format, and features that need a database are built in SQL behind `ProjectStore`. Whether the JSON
formats also stay a writable store with a smaller, declared feature set is decision
[0.17](../roadmap/decisions.md#d-0-17), decided by [ADR 0014](0014-store-capabilities.md).

## Superseded in part 2026-12-03

[ADR 0015](0015-json-project-store.md) replaces `project.oecdb`, `backup.oecdb` and the SQL features with the
project's JSON files, an operation journal and features built on files. The rest of this ADR stands: the project
folder, `Name.oecproj`, library items, documents and models as files, `ProjectStore` and `.oecz`.

## Links

- [storage.md#storage](../architecture/storage.md#storage), [storage.md#backups-and-integrity](../architecture/storage.md#backups-and-integrity)
- [Roadmap 0.3](../roadmap/phase-0-decisions.md#0-3), related 0.8 (browser storage)
- Related: [ADR 0002](0002-operations-write-path.md), [ADR 0008](0008-network-share-collaboration.md)
