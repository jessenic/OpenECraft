# ADR 0013: Harness design in the editor

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [D-AG26](../roadmap/decisions.md#d-ag26) (gap [AG-26](../architecture/coverage.md#ag-26-scope-of-harness-and-cable-design-adr)) |

## Context

The gap lists the harness and cable design capabilities: connector, wire and clip libraries, 3D harness design, auto
routing, nailboard drawings, harness variants and revisions, and exchange with the schematic (coverage rows E-27-001,
E-27-010, E-27-040, E-27-050, E-27-060, E-27-070, E-27-091; see
[27-harness-cable-prod.md](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/27-harness-cable-prod.md)). Today
`crates/openecraft-core/src/harness.rs` groups connections into harnesses with lengths, end treatment and connectors,
`nailboard.rs` and `routing3d.rs` exist, and exports go to KBL and a harness interface
([harness-interface.md](../harness-interface.md)). There is no design model. The options were exchange only, another
application on the same engine, or part of the editor.

## Decision

Harness and cable design is part of the model and is fully integrated into the editor, in Rust.

- It is built on the other kinds, not beside them: the 3D layout space and its placements
  ([ADR 0011](0011-3d-snap-pairs-then-constraints.md)), the routing network and routes of the connection
  ([ADR 0009](0009-connections-on-definition-points.md) for the connection key), and the line kinds.
- Harness items (connectors, wires, clips, tubing) are library items in the standards ([ADR 0006](0006-standards-as-library-items.md)),
  with properties from the schema registry ([ADR 0005](0005-schema-registry.md)).
- A harness, its variants and its revisions are objects in the project with IDs ([ADR 0001](0001-object-ids.md)); every change
  is an operation ([ADR 0002](0002-operations-write-path.md)), so several designers can work in one project.
- Routing and auto-routing run as incremental queries and jobs ([ADR 0004](0004-incremental-analysis.md)); manual routes are
  stored records that the query respects.
- KBL and the harness interface stay as import and export formats.
- Detailed tables go into a new architecture section before the first implementation item, after the layout and routing
  kinds are fixed.

## Consequences

- Positive: one editor and one data model from schematic to harness; schematic changes can flow into the harness through
  the shared connection keys; plugins and agents reach harness design through the same API.
- Negative: a large scope: library, 3D routing, nailboard output and manufacturing exports to build and keep; the layout
  (AG-08), routing (AG-09) and line (AG-11) kinds must be designed with harness needs in mind.
- Rules out: treating harnesses only as an exchange file, and a second program with its own project format.

## Alternatives considered

- **A. Out of scope, exchange only.** Nothing to build in the architecture; users keep a second tool.
- **B. Another application on the same engine.** Shares the engine, but splits UI, project handling and users.

## Links

- [coverage.md AG-26](../architecture/coverage.md#ag-26-scope-of-harness-and-cable-design-adr), [harness-interface.md](../harness-interface.md)
- [Decision D-AG26](../roadmap/decisions.md#d-ag26)
- Related: [ADR 0011](0011-3d-snap-pairs-then-constraints.md)
