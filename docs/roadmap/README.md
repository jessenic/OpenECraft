# OpenECraft roadmap

The plan for building OpenECraft to EPLAN parity and beyond, without building anything twice: decisions first, then
the foundations (object model, operations, storage, queries, speed), then the features of every area on those
foundations. Every gap of the [EPLAN reference](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/README.md) is a roadmap item here or is left out
on purpose (`✗` with a reason).

Basis: `master` at bc21060d (27 November 2026); what the code could already do then is in [baseline.md](baseline.md).
Sizes are relative effort: S, M, L, XL.

## Phases at a glance

| Phase | Goal | Needs | File |
| --- | --- | --- | --- |
| 0 | Decisions: ADRs, open questions | – | [phase-0-decisions.md](phase-0-decisions.md), [decisions.md](decisions.md) |
| 1 | Local speed and quick parity on the current model | 0 | [phase-1-speed.md](phase-1-speed.md) |
| 2 | Foundations: object model, operations, queries, properties | 0 | [phase-2-object-model.md](phase-2-object-model.md) |
| 3 | Foundations: project file, storage, libraries, standards, history | 2 | [phase-3-project-file.md](phase-3-project-file.md) |
| 4 | EPLAN parity: the features of every area, on the new model | 2, 3 (per item) | [phase-4-parity/](phase-4-parity/README.md) |
| 5 | Co-authoring and enterprise | 3 | [phase-5-co-authoring.md](phase-5-co-authoring.md) |
| 6 | Beyond EPLAN | 2 to 5, per item | [phase-6-beyond.md](phase-6-beyond.md) |
| C | Content: symbols, catalogs, forms, manual, translations | runs alongside | [content.md](content.md) |

The **Needs** column of each item decides when it can start, not its phase (decided 2026-12-03,
[D-S11](decisions.md#d-s11)): an item starts when every item it needs is done, so phase-3 items run while phase 2 is
open, and the few phase-4 items that need a phase-5 or phase-6 item wait for it. The phases give the order of
emphasis; items within a phase can be built in parallel.

## Item numbers

- `<phase>.<n>` (for example `2.7`, `C.4`): platform items of a phase.
- `F<area>.<n>` (for example `F08.3`): feature items of phase 4, one file per area of the reference
  (`08` = [terminals and plugs](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/08-terminals-plugs.md)).
- `ADR-…`, `D-…`: decisions, in [decisions.md](decisions.md).

Numbers never change once given; a dropped item keeps its number with the note "dropped". Link to an item as
`phase-2-object-model.md#2-7` or `phase-4-parity/08-terminals-plugs.md#f08-3`.

## How the reference and the roadmap stay linked

Each row of the reference names its roadmap item in the **Where** column, and each item lists the reference rows it
covers. The row is the source; the item lists are rebuilt from the rows. The architecture behind the foundation
items is in [../architecture/](../architecture/README.md); the check that it carries every area is
[../architecture/coverage.md](../architecture/coverage.md).
