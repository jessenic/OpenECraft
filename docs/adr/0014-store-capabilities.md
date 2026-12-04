# ADR 0014: JSON and SQLite projects, with store capabilities

| | |
| --- | --- |
| **Status** | Accepted 2026-12-02; superseded 2026-12-03 by [0015](0015-json-project-store.md) |
| **Roadmap item** | [0.17](../roadmap/phase-0-decisions.md#0-17) |

## Context

[ADR 0003](0003-project-folder-and-store.md) makes `project.oecdb` the working format and keeps `.oec` and the split
JSON files for export and git. On [nilres/OpenECraft#362](https://github.com/nilres/OpenECraft/issues/362) the
maintainer asked to keep the JSON formats as stores, so that the architecture scales from a single JSON file to large
databases, and a contributor whose team keeps electrical projects in git asked for a format a plain diff can read. The
maintainer proposed that each store report what it can do and the engine turn features on or off to match.

## Decision

- Both are project stores behind `ProjectStore`: JSON (`.oec`, `.oecp`, a project folder of split files) and SQLite
  (`project.oecdb`). Projects convert between them without loss, and both pack into `.oecz`.
- `ProjectStore` reports its capabilities. The editor, the command line and MCP hide or disable what a store lacks and
  say why.
- SQLite stays the default for new projects and the store new features are built on. Features that need a database
  are written in SQL and are SQLite only; they are not held back for JSON.
- JSON projects save on request or after idle time, through a journal over the files of one save, so a crash leaves
  the old or the new project.
- A JSON project may keep a local `history.oecdb` beside its files for history and audit views; it is kept out of git.

| Capability | JSON | SQLite |
| --- | :-: | :-: |
| Readable text files; git diff, blame and pull request review | ✓ | – |
| Every edit saved as its own transaction | – | ✓ |
| Fast open and queries on large projects | – | ✓ |
| Full history, revisions and comparisons, undo across sessions | with `history.oecdb` | ✓ |
| Branches merged per property, review in the editor or on the server | – | ✓ |
| Integrity checks and backups while open | – | ✓ |

## Consequences

- Positive: small projects and git users keep text files; large projects and teams get the database; one interface.
- Positive: SQL stays the one place for database features, so Postgres later reuses them.
- Negative: two stores to test and to version; every format change needs a SQLite migration and a folder layout
  version. The conformance suite runs on both.
- Negative: the UI must explain a disabled feature on a JSON project.
- Rules out: building a feature twice, once in SQL and once over the JSON files.

## Alternatives considered

- **SQLite only, JSON as export (ADR 0003 as written).** One store, but teams that keep projects in git lose their
  workflow.
- **Every feature on both stores.** Keeps parity, but history, branches and queries would need a second implementation
  over files.

## Superseded 2026-12-03

[ADR 0015](0015-json-project-store.md) makes JSON the one store and builds the features of the table above on files,
so there are no store capabilities to declare and no feature is built for SQLite.

## Links

- [storage.md#interchange](../architecture/storage.md#interchange), [ADR 0003](0003-project-folder-and-store.md)
- [Roadmap 0.17](../roadmap/phase-0-decisions.md#0-17), item [3.24](../roadmap/phase-3-project-file.md#3-24)
