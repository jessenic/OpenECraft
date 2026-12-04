# ADR 0012: Sections as saved filters

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [D-AG21](../roadmap/decisions.md#d-ag21) (gap [AG-21](../architecture/coverage.md#ag-21-working-sections-subprojects-and-scoped-rights-adr)) |

## Context

Several people must work on parts of one project with edit rights limited to their part, and exports must be limited to a
part. Today the project server locks pages and project-wide data separately
(`crates/openecraft-core/src/collab.rs`), and `crates/openecraft-core/src/sections.rs` is something else: a tree of numbered
page sections. There is no scope that selects objects other than pages (devices, terminals, cables) and no subproject.

## Decision

As in EPLAN, a working section is a **saved filter** ([E-01-140](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)); a subproject is a branch
limited to a section that merges back ([E-01-131](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).

- **Section.** A view definition with a root kind and a filter, stored in the project. It holds no list of members: the
  filter is evaluated on the objects. Any structure identifier or property can be a criterion; an empty filter is allowed.
  The filter is written in the format language ([ADR 0007](0007-format-language.md)).
- **Edit rights.** A grant is (operation kind, section) for a user or role. The host checks an operation against it when it
  puts the operation in order ([ADR 0002](0002-operations-write-path.md)): allowed if every object it touches is in a section
  the grant names, judged on the object before and after, so an edit cannot move an object out of reach unseen. A refusal
  is a rejection with the reason.
- **Export scope.** An export, a report or a backup can be limited to a section with the same filter.
- **Subproject.** A branch of the objects the filter selects at the time of branching, handed to one person; objects
  outside are read-only context. It merges back like any branch and the merge refuses and reports an operation outside the
  section. While out, the section is held by it and the host rejects edits to its objects from the main project unless the
  administrator releases it ([E-01-143](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).
- The section table shows overlaps (a query over two filters), editors and who holds each.

## Consequences

- Positive: one mechanism for rights, export scope and subprojects; sections follow the data when objects change; no
  membership lists to keep in step.
- Negative: rights are evaluated per operation against two states, which costs work on the host; a filter that changes
  its objects after a subproject was cut can surprise, so the subproject fixes the objects at branch time.
- Rules out: sections as explicit lists of members, and page locks as the only scope.

## Alternatives considered

- **Member lists per section.** Easy to see, but drift when objects are added or renamed.
- **Section = page range or structure node only.** Too narrow: devices and cables cut across pages.
- **Per-object rights.** Finer, but unmanageable to administer.

## Links

- [collaboration.md#working-sections-and-subprojects](../architecture/collaboration.md#working-sections-and-subprojects), [queries.md](../architecture/queries.md) (views)
- [Decision D-AG21](../roadmap/decisions.md#d-ag21)
- Related: [ADR 0002](0002-operations-write-path.md), [ADR 0008](0008-network-share-collaboration.md)
