# ADR 0007: The format language of block properties

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [0.14](../roadmap/phase-0-decisions.md#0-14) |

## Context

As of 2026-11-30, computed texts existed in several unrelated forms: the project-template formulas of
`crates/openecraft-core/src/formula.rs` (since moved to `openecraft-base`) (numbers, strings, `if`, `step`, a handful of math functions), report column
code in `crates/openecraft-core/src/reports/` (now `openecraft-analysis`), and per-feature text assembly in Rust. Reports, filters, labels and checks
cannot share an expression, and a user cannot define a computed property without a code change.

## Decision

One small expression language, the **format language**, computes every block property and is used by report definitions,
filters, checks, numbering, labels and exports ([properties.md](../architecture/properties.md#block-properties-and-formats)).
The visual format dialog edits the same parsed tree.

- **Shape.** Expressions with `let`, nested `if ... else`, `match` over values and ranges, comments, and functions
  for text, regular expressions, arithmetic, logic, empty values, aggregates, lookups, dates and units.
- **Paths.** Navigation from the object to related ones (`self.representation(multi_line).connection_point(2).connection.target.name`),
  with filters and aggregates; the same paths the API, command line and MCP use to read the project.
- **Sets** (`filter`, `map`, `sort`, `distinct`, ...) are bounded by the project. There are no loops, and no access to files,
  network or clock; dates come from project and revision dates.
- **Units** are part of values; calculation is in SI and the result keeps its unit.
- **Names bound to IDs.** A format is written with names; when it is saved each name is bound to the hidden ID of its
  property, so a rename does not break it ([ADR 0001](0001-object-ids.md), [ADR 0005](0005-schema-registry.md)).
- **Deterministic and bounded.** A format compiles once (found by the hash of its text) to compact byte code, has a cost
  estimate, and a step budget per evaluation that yields an error value, never a time limit. Math comes from one portable
  library so results are identical natively, in the browser and on the server. A cycle is an error.
- **Dependencies recorded** while evaluating, which feeds the reverse index of the incremental queries
  ([ADR 0004](0004-incremental-analysis.md)).
- **Extensible.** Plugins add functions through the registry and declare them pure and their cost.

## Consequences

- Positive: one language to learn and test for properties, reports, filters and checks; readable, diffable and writable by
  agents; fast and the same everywhere.
- Negative: it is a language to design, document and keep compatible: changes are versioned and old formats upgraded
  ([versions.md](../architecture/versions.md#schema-evolution-and-versions)). The existing template formulas must become
  a subset or be converted.
- Negative: no loops and no I/O rule out some custom logic; that needs a plugin function.
- Rules out: element lists as the stored form of a format, and general scripting inside a format.

## Alternatives considered

- **List of elements, as a dialog list.** Easy for forms, but not readable in diffs, not nestable and not writable by
  agents.
- **Embed a general scripting language** (Lua, JavaScript, WASM). Powerful, but unbounded cost, platform differences
  and no dependency recording.
- **Rust closures or plugins only.** Fast, but a user cannot define a property without a build.

## Links

- [properties.md#block-properties-and-formats](../architecture/properties.md#block-properties-and-formats), [queries.md#computation-and-extensibility](../architecture/queries.md#computation-and-extensibility)
- [Roadmap 0.14](../roadmap/phase-0-decisions.md#0-14)
- Related: [ADR 0004](0004-incremental-analysis.md), [ADR 0005](0005-schema-registry.md)
