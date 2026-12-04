# ADR 0002: Operations as the only write path

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [0.2](../roadmap/phase-0-decisions.md#0-2) |

## Context

Today a front end mutates the `Project` directly and `History` finds the change by comparing a snapshot with the last
committed state (`crates/openecraft-core/src/history.rs`, at most 200 steps, each a full clone of the project;
[AGENTS.md](../../AGENTS.md): "just mutate the `Project`"). That is simple and gives undo for free, but it tells nothing
about what changed or who did it. The project server merges whole locked parts (`crates/openecraft-core/src/collab.rs`),
so two users cannot edit one page. The command line, the MCP server and plugins reach the project through
`openecraft-api` commands that also mutate it in place.

## Decision

Every change to a project, from any front end, is a typed, versioned, invertible operation applied by the engine. There
is no other write path.

- An operation names objects by ID ([ADR 0001](0001-object-ids.md)), for example "set property 812 of object 5,231 to 16 A".
- A transaction groups operations (a macro insertion, a drag). Each client has its own undo stack of groups; undo is a new
  operation by the same client, refused when a later edit touched the same property
  ([operations.md#undo-in-shared-sessions](../architecture/operations.md#undo-in-shared-sessions)).
- Each operation records client, time, front end (editor, command line, MCP agent, plugin) and the command.
- A batch defers recomputing and redrawing until it ends.
- The command registry of `openecraft-api` stays the way to call functions; a command's body emits operations
  instead of mutating the project.
- Automatic names and numbers are allocated by the engine where operations are put in order
  ([operations.md#allocation](../architecture/operations.md#allocation)).

## Consequences

- Positive: undo, history, branches, revisions, audit, co-authoring and the operation log come from one mechanism; an
  AI agent's work is attributable and reversible; per-operation rights can be checked in one place.
- Positive: incremental queries ([ADR 0004](0004-incremental-analysis.md)) get the exact set of changed properties
  instead of diffing snapshots.
- Negative: all existing mutations of the model (editor tools, the 150 or so built-in commands, importers) must be moved
  to operations; during the move the snapshot history stays as a fallback for code not yet converted.
- Negative: every new feature must define its operations and their inverses.
- Rules out: direct field writes outside the engine and history by snapshot comparison as the long-term design.

## Alternatives considered

- **Keep snapshot comparison and derive a diff.** No migration, but a diff of a large project per edit is slow and loses
  intent (a rename looks like a delete and an insert).
- **CRDTs.** Merge without a host, but heavy, hard to reason about for property-level rules and rights; a host or server
  orders edits instead ([README of the architecture](../architecture/README.md)).
- **Operations only for collaboration.** Two write paths that drift apart.

## Links

- [operations.md#operations-and-history](../architecture/operations.md#operations-and-history)
- [Roadmap 0.2](../roadmap/phase-0-decisions.md#0-2)
- Related: [ADR 0015](0015-json-project-store.md) (operations are journalled as made and folded into the files), [ADR 0008](0008-network-share-collaboration.md)
