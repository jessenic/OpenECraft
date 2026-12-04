# ADR 0011: 3D snap pairs, then constraints

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [D-AG08](../roadmap/decisions.md#d-ag08) (gap [AG-08](../architecture/coverage.md#ag-08-3d-layout-space-assemblies-mates-mounting-logic-drilling-and-nc-data-adr)), solver item 6.17 |

## Context

The 3D layout needs positions for parts: transforms, an assembly hierarchy, mounting points and areas, and drilling and
connection patterns. Today `crates/openecraft-core/src/model/panel.rs` holds enclosures, faces and items with a place, and
`crates/openecraft-core/src/mounting.rs` is a workshop checklist. There is no constraint model. The open question was
whether mates are constraints solved by the engine, or placements with mounting-point snapping only; if the first
feature stored only snapping, adding constraints later could force a storage change.

## Decision

Both, in stages, with one storage model.

1. **First: pairs of handles and mounting points with snapping.** A part has mounting points (handles) and the enclosure,
   rail or plate has matching mounting features; the user snaps a part's handle onto a mounting point
   ([E-16-084](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/16-panel-layout.md)). The result is a placement with a transform and a parent.
2. **Later: parametric constraints** kept by a constraint solver (roadmap item 6.17). Constraints are stored in the same
   model from the start (as records that relate two placements and mounting features, with a kind and parameters), so the
   solver adds no storage change. Until the solver exists the constraint records are kept and evaluated as snap pairs.
- 3D placements are functions of their devices ([object-model.md](../architecture/object-model.md)), with IDs
  ([ADR 0001](0001-object-ids.md)); every change is an operation ([ADR 0002](0002-operations-write-path.md)).
- The solver is an incremental query that proposes transforms ([ADR 0004](0004-incremental-analysis.md)); a user
  edit stays authoritative.
- The storage tables (spaces, placements, mounting features, patterns, registry of item and plane types) are specified in
  a new architecture file `layout-3d.md`, as listed in the gap.

## Consequences

- Positive: the first 3D features ship without a solver; no storage migration when the solver arrives; the model matches
  how mounting is described in the reference.
- Negative: constraint records have to be designed now, before any solver exists; two behaviours (snap now, solve later)
  must give the same result on existing placements, so the solver needs regression projects.
- Rules out: placement by transform only with no relation records, and a solver whose result is stored in the project instead of
  proposed.

## Alternatives considered

- **Snapping only, add constraints later.** Smallest start, but a later storage change.
- **Full constraint solver first.** Most capable, but delays every 3D feature and risks a rewrite when the first solver
  design proves wrong.

## Links

- [coverage.md AG-08](../architecture/coverage.md#ag-08-3d-layout-space-assemblies-mates-mounting-logic-drilling-and-nc-data-adr), [object-model.md](../architecture/object-model.md), [speed.md](../architecture/speed.md) (3D budgets)
- [Decision D-AG08](../roadmap/decisions.md#d-ag08)
- Related: [ADR 0013](0013-harness-design-in-editor.md)
