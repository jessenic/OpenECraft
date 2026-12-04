# ADR 0004: Incremental analysis off the UI thread

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [0.4](../roadmap/phase-0-decisions.md#0-4) |

## Context

As of 2026-11-30, `Session` in `crates/openecraft-session` already builds the analysis (`openecraft_core::analysis::Analysis`: netlist,
checks, report tables, device index) in a background thread for a history revision and keeps page scans of the last
analysis so only changed pages are scanned again; reports are built on demand (`Analysis::report`). That is page-level
granularity: an edit invalidates the analysis of the page, and the revision is a single counter (`History::rev`). It is
not property-level, results are not stored across sessions, and the web build has no threads for the same job.

## Decision

Derived values (nets, cross references, checks, reports, routing, block properties) are incremental queries over
immutable snapshots, in the style of `salsa`.

- Each query records the properties and sets it read; an operation marks exactly the queries that read what it changed
  ([ADR 0002](0002-operations-write-path.md)). Libraries are durable, so page edits skip them.
- Early cut-off: a recomputed value equal to the old one does not recompute its dependents. Out of date is a mark, not
  a queue; superseded work is cancelled.
- The UI thread only draws. Visible page results are computed first; the rest runs as jobs that can be cancelled and
  report progress and partial results, on threads natively, on a Web Worker in the browser, or on a server.
- Results are cached in `.cache/`, one cache layer with the open cache: the results of a page are keyed by the hash of
  its engineering file, the engine version and the language, global results are rebuilt from them; the cache can
  always be rebuilt (amended 2026-12-03, [queries.md](../architecture/queries.md)).
- Results are deterministic and identical on native, WASM and server.
- Budgets (edit of 10,000 block properties: visible page in under 100 ms; open without computing cached results) are
  enforced by the benchmark gate of the merge train at 500, 2,000 and 5,000 pages, with limits tightened as work lands
  ([speed.md](../architecture/speed.md)).

## Consequences

- Positive: editing time depends on what changed, not on project size; plugins and checks plug in as queries.
- Positive: the same job API runs locally and on a server.
- Negative: every analysis must declare its inputs; a missed dependency shows stale data, so each query needs a test that
  an edit invalidates it.
- Negative: more machinery than a full rebuild per edit; WASM threading needs a Worker design.
- Negative: memoized results cost memory; results of pages not shown are dropped after some revisions and inputs of
  removed pages are evicted ([plan 2.4](../roadmap/plans/2-4-incremental-queries.md), decided 2026-12-03).
- Rules out: a full analysis rebuild per edit and computation on the UI thread.

## Alternatives considered

- **Keep per-page rebuilds.** Works at current sizes; the budgets at 5,000 pages are out of reach.
- **Hand-written invalidation lists.** Fast to start, but they drift as features are added.
- **A server-only job runner.** Breaks local-first and offline work.

## Links

- [queries.md#computation-and-extensibility](../architecture/queries.md#computation-and-extensibility), [speed.md](../architecture/speed.md)
- [Roadmap 0.4](../roadmap/phase-0-decisions.md#0-4)
- Related: [ADR 0007](0007-format-language.md) (block properties are the largest workload)
