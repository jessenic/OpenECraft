# ADR 0009: Connections with data on definition points

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [D-AG02](../roadmap/decisions.md#d-ag02) (gap [AG-02](../architecture/coverage.md#ag-02-stable-identity-and-stored-data-of-derived-connections-nets-and-potentials-adr)) |

## Context

A connection in OpenECraft is derived from lines and connection points (`crates/openecraft-core/src/netlist.rs`), so it has no
stable identity, yet users enter data on it: a number, a colour, a cross-section, a cable core. Today
`crates/openecraft-core/src/conndef.rs` already has connection definition points that are placed on a wire and give
the number, colour and cross-section of the whole connection, and wires are identified by the designations of their
connection points (`harness.rs`). The architecture needs an identity and a storage place for that data that survives a
redraw, a split by a device and a standard switch.

## Decision

As in EPLAN, connections are generated from the drawing; data entered on a connection is stored on **connection definition
points** placed on the line ([E-06-001](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/06-connections.md), [E-06-021](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/06-connections.md)).

- There is no `connections` record kind. The connection query yields connections from lines and connection points.
- `definition_point` is an object kind with an ID ([ADR 0001](0001-object-ids.md)): line, position `t` (0 to 1), a target
  (`this` connection or `bundle`) and property values with the usual override levels. A pre-planned connection with no line
  names its two connection points.
- A generated connection's key is the pair of connection point IDs it joins, ordered by the source and target rule
  ([E-06-005](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/06-connections.md)); reports, routing, numbering and cable cores refer to this key.
- A connection's value comes from the strongest source: its definition point, the cable definition line it crosses, its
  potential, the project setting ([E-06-021](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/06-connections.md)).
- A split keeps the point on the end whose line carries it; a join applies both, the nearer to the source wins and a check
  reports it; a point left without a line is reported, not deleted.
- Edits in a navigator or report write to the connection's definition points, placing one if there is none.

## Consequences

- Positive: no stale connection rows; behaviour users know from EPLAN; macros store points, not connections; the data
  survives redraws and standard switches because point IDs are kept.
- Negative: the key changes when an endpoint point is replaced; users must understand that numbers live on points; the
  existing `conndef.rs` and the wire fields that hold numbers must be moved to points.
- Rules out: a stored connection record with an own ID and a number written directly on a derived net.

## Alternatives considered

- **Stored connection records.** A stable ID, but every redraw must reconcile them with the drawing and stale records
  appear.
- **Data on the wire segment.** Simple, but a line split by a device or a bend loses or duplicates the data.
- **Store on the two connection points.** Stable, but a net of more than two points and a pre-planned connection fit badly.

## Links

- [domain-model.md#connections-and-definition-points](../architecture/domain-model.md#connections-and-definition-points)
- [Decision D-AG02](../roadmap/decisions.md#d-ag02)
- Related: [ADR 0001](0001-object-ids.md)
