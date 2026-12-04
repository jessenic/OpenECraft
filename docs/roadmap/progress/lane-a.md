# Lane A progress

Lane A owns roadmap [2.3](../plans/2-3-operations.md) (operations) from PR 4 to the last PR, then
[2.4](../plans/2-4-incremental-queries.md) (incremental queries) from A2 to C3. When blocked it takes phase-2 items on
queries, the navigator and commands that no open pull request claims. Pull requests go into `arch/next`, titled
`[A] <item>: <title>`.

State on 2026-12-03, 17:00 (order changed 2026-12-03: finish 2.3 first, then 1.2, 2.5 and 1.3).

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.3 PR 1 to 3 | #22, #28, #34 | | Merged (engine, History over it, write guard) |
| 2.4 A1 | #37 | `feat/query-engine` | Merged (arch/next `92d752c1`) |
| 2.3 PR 4 | #42 | `feat/commands-through-engine` | Merged, train 8 (arch/next `75cc99bb`); website logs as `Origin::Editor`; undo test covers commands without parameters plus 5 with |
| 2.3 PR 5 | #46 | `feat/typed-ops` | Merged, train 9 (arch/next `d733ed17`); only delete, cut and paste emit typed ops so far: the canvas place / move / rotate tools and the drag txn (replacing `can_commit`) move to the editor PR of 6 to N |
| 2.3 PR 6 | #64 | `feat/typed-pages` | Merged, train 11 (arch/next `6e9b236b`): the command context `Ctx`, the `TYPED` table; `delete_page` and `sort_pages` typed, the other pages commands wait for the section table (PR 8) |
| 2.3 PR 7 | #72 | `feat/typed-devices` | Merged, train 12 (arch/next `ca915013`): devices commands typed (`TypedOp::Device` keyed by tag, `PartRow`); 4 commands stay legacy |
| 2.3 PR 8 | #73 | `feat/typed-structure` | Merged, train 12: `TypedOp::SetField`; sections, cross references, structure commands typed; `set_page`, `rename_structure`, structure boxes wait on id-keyed device ops |
| Upstream sync 1 | #77 | `sync/upstream-1` | Merged (arch/next `eb0047e2`): upstream master `701aa58c` |
| 2.3 PR 9 | #85 | `feat/typed-drawing` | Merged; step tests #94 merged |
| 2.3 PR 10 | #86 | `feat/typed-wiring` | Merged |
| 2.3 PR 11 | #101 | `feat/typed-terminals` | Merged |
| 2.3 PR 12 | #103 | `feat/typed-small-areas` | Merged: 13 small areas |
| 2.3 PR 13 | #104 | `feat/typed-medium-areas` | Merged (arch/next `42d98d16`): 14 medium areas; `place_installation`, `generate_meter_cabinet` stay legacy |
| 2.3 PR 14 | #106 | `feat/typed-large-areas` | Remerged twice (over lane B's #90 / #92: `legacy_writes.txt`); quick tests and clippy green; queued at `1c0d50b1` |
| 2.3 PR 15 | #107 | `feat/typed-last-areas` | Remerged with arch/next and #106 (TYPED lists of both kept); queue after #106 lands; adds the fix-ups (glands, structure boxes) inside `ctx.edit` in host.rs `run_txn` |
| 2.3 PR 16 | #112 | `feat/no-legacy-op` | Draft, stacked on #106 / #107; Opus review done, findings fixed: `Op::Legacy`, `legacy_edit`, `FIELD_OPS` removed; `engine::diff` makes every step typed (objects by id with reorders, page update, `SetField` per field; whole objects only where ids repeat); commit cost unchanged (~9 ms on `bench_project(120)`) |
| 2.3 PR 11 to N | | | After PR 6: one PR per `builtin/<area>.rs` in parallel (devices, structure, properties, drawing, wiring, terminals, then the rest), editor panes, canvas place / move / rotate and the drag txn |
| 2.3 last | | | `Op::Legacy` goes with PR 16; what stays of the last PR: the writes of `legacy_writes.txt` (`legacy_mut()` and `&mut Project` outside a step) become explicit edits, then `History::track`, `legacy_mut` and the allowlist go: done together with 1.2 (removing `track_as`) |
| 2.4 A2 | #43 | `feat/change-sets` | Merged, train 8; the train added: a replaced project is a change of everything |
| 2.4 A3 | #44 | `feat/query-bench` | Merged, train 8 (was already met by A1 and 1.1; pins the generator) |
| 2.4 B1 | #47 | `feat/query-index` | Merged, train 9 |
| 2.4 B2 | #48 | `feat/query-netlist` | Merged, train 9; cold build 157 ms against 107 ms legacy on `bench_project(200)`, unconnected move 35 ms; `page_fingerprint` and the legacy path stay until C3 |
| 2.4 B3 | #57 | `feat/query-wiring` | Merged, train 10 (arch/next `1ab4d991`) |
| 2.4 B4 | #63 | `feat/query-routing` | Merged, train 11: `routing_component` and `route` queries; `kept`, `rerouted`, `routes_pending` not yet queries; an unroutable route drops the straight ways out of its own component only |
| 2.4 B5 | #58 | `feat/query-reports` | Merged, train 10; rack elevation and PV strings declare their reads, the other reports are on the ratchet `reads_everything.txt` |
| 2.4 B6 | #59 | `feat/query-checks` | Merged, train 10; checks have a local / global scope; 41 checks on the ratchet |
| 2.4 C1a | #74 | `feat/query-session` | Merged, train 12: session counters, stale flag, warm index snapshot |
| 2.4 C1b | #87 | `feat/query-session-db` | Merged |
| 2.4 C2 | #97 | `refactor/query-facade-clients` | Merged |
| 2.4 C3 | #99 | `refactor/query-delete-legacy` | Merged: legacy path removed, randomised incremental-equals-full test |
| 2.4 D1 to D3 | | | Wait on 2.3, 2.6 / 2.7 and 1.1 |
| 2.45 PR 1 | #45 | `refactor/core-base` | Merged (from lane D) |
| 2.45 PR 2 | #65 | `refactor/core-formats` | Merged, train 11 (arch/next `6e9b236b`) |
| 2.45 PR 3 | #91, #95, #96 | `refactor/core-analysis*` | Merged in three slices: crate `openecraft-analysis` |
| 2.46 PR 1 to 3 | #98, #100, #102 | `refactor/panes-without-app*` | Merged: ratchet `panes_on_app.txt`, 12 panes moved |
| 2.46 PR 4 | #105 | `refactor/panes-without-app-4` | Merged (arch/next `1d712499`): harness, preplanning, process, templates; their writes still use `legacy_mut()` |

## Resume point (2026-12-03, stopped on request)

- The 04:10 train merged #104 and #105.
- Next: remerge `feat/typed-large-areas` (#106) with arch/next, keep both sides in `engine/ctx.rs` and
  `legacy_writes.txt`, `git lanes ready`; after it merges the same for `feat/typed-last-areas` (#107).
- Then: 2.3 `place_installation` and `generate_meter_cabinet`, the remaining `legacy_writes.txt` lines, editor
  canvas tools and drag txn, 2.3 last (remove `Op::Legacy`; it unblocks 3.26, 2.2b and the spine).
- After 2.3 last: [1.2](../phase-1-speed.md#1-2) (remove `track_as` and the per-frame `Index::build`), then
  [2.5](../phase-2-object-model.md#2-5) jobs API and [1.3](../phase-1-speed.md#1-3) on it; 2.46 PR 5+ (move the PR 4
  panes' writes to `Session::edit`, the rest of `panes_on_app.txt`); 2.4 D1 after 2.3.
- Worktree ownership flips back to the Entra ID owner (seen in `lanes-train` at 04:00): retake with takeown.

## Notes

- 2.3 PR 4 to 5 touch core files every lane touches: keep them small and merge fast.
- Lane A also ran the history before the lanes ([../progress.md](../progress.md)); its last merge trains were 6
  (#34, #36) and 7 (#37, #38, #39).
- 2.6 PR 4 was built twice: #39 (lane A, before the lanes existed) and lane B's #35. #39 is the one merged; #35 was
  asked to stand down (comment on #35).
- Lane D (architecture review, 2026-12-01) asked: finish 2.3 and 2.4 before any 2.19+ domain item; after PR 5 lands,
  fan PR 6 to N out wide; give the "reads everything" wrapper (P-5) a ratchet file like `legacy_writes.txt` in the
  2.4 PR that adds it (B5/B6). Lane D's 2.45 (`openecraft-base` leaf crate) merges after lane A's train of #42 to #44
  or rebases onto it; lane A tells lane D before PR 5 merges.
- 2026-12-01: lane A took over lane D ([lane-d.md](lane-d.md)) from the architecture review session. Order: after the
  train of #42 to #44, merge arch/next into `refactor/core-base` (#45, 2.45 PR 1), fix the CORE_RULES and
  `docs/architecture.md` lines, run all three gates including the full `cargo test --workspace`, measure
  `cargo check -p openecraft-core` from clean before and after, merge with a train. Then 2.45 PR 2 (output formats)
  after 2.3 PR 5, PR 3 (analysis), and 2.46 after the editor part of 2.3 PR 6 to N. To judge on #45: the rules among
  the 16 moved modules are no longer pinned by CORE_RULES; `read_zip_limited` became `pub`.
- Train 8 (2026-12-02): #42, #43, #44 and #45 merged into arch/next `75cc99bb`; all three gates green (3 known
  warnings). Build scripts crash (`0xc0000005`) when a worktree sits in the Temp folder: keep train worktrees under
  `.claude/worktrees/`.
- Train 9 (2026-12-02): #46, #47 and #48 merged into arch/next `d733ed17`; one conflict in `analysis.rs` (the
  `Cache` holds both the B1 index and the B2 queries); all three gates green (3 known warnings).
- Train 10 (2026-12-02): #57, #58 and #59 merged into arch/next `1ab4d991` after a remerge over lane C's #51;
  B5 and B6 both added `reads_everything.txt` and its test, merged into one file with both tests; gates green.
- Train 11 (2026-12-02): #63, #64 and #65 (lane D's 2.45 PR 2) merged into arch/next `6e9b236b`; clean merge, gates green.
- Upstream sync 1 (2026-12-02): upstream master `701aa58c` (19 commits) merged into arch/next `eb0047e2` with #80;
  48 conflicts resolved toward the target architecture (history stays the engine's with `begin_group` /
  `end_group` and `Engine::join_last`; PDF writing stays in `openecraft-formats`; new editor and CLI writes go
  through `Session::edit`; the 9 new built-in properties appended as ids 467 to 475). Ratchets raised in
  `584e669c`, each line naming its upstream PR. Full gates green (nextest 4308 passed). Upstream syncs from now
  on: roughly weekly, as lane A's next train.
- Overlaps of the sync with the roadmap:
  - #352 and #377 (IEC 81346: letter-code schemes as a plugin extension point, aspects == and #, type
    designations %, further designations, letter classes, project letter codes) against 2.2 (lane B): treat 2.2
    as partly done.
  - #360 / #376 and the other new commands against 2.3 PR 7 to N: CLI `save_macro`, `list_macros`,
    `delete_macro`, `insert_library_macro`; builtin `make_macro`, `list_letter_codes`, `set_letter_code`,
    `list_type_designations`, `list_letter_classes`, the 8 `grid.rs` commands (#355); CLI `letter_schemes`,
    `set_letter_scheme`; the output tools of `openecraft_api::output` (`add_page` writes; `check`, `report`,
    `export` should read through queries).
  - #337 / #357 (AI assistant, crate `openecraft-assistant`, MCP host) against 3.21 (lane C): the assistant pane
    writes through `EditorHost` with `legacy_mut` and groups undo steps; lane C to move its tool writes onto
    `Plugins::run_txn`.
- Train 12 (2026-12-02): #72, #73 and #74 merged into arch/next `ca915013` after a remerge over lane C's #67 and
  #69; PR 7 and PR 8 both extended the engine (Device / PartRow and SetField, kept side by side); the upstream
  `set_letter_code` keeps 4 legacy writes in `structure.rs`. Full gates green (nextest 4332 passed).
- The properties area of 2.3 waits until lane B's #62 and #68 (properties) merge; drawing and wiring go first.
- Superseded 2026-12-02: this machine used the shared target folder `C:/cargo-target`; a shared `target-dir` builds
  the wrong code ([README](README.md#read-first-changes-of-2026-12-02)), so it is removed. `rust-lld` stays.

## Questions for the owner

2. Plan 2.3's last PR says the bypass test fails any `&mut Project` outside `engine/`. About 535 of the 1,276
   counted sites are core helpers (`ops`, `sections`, `numbering`, ...) that run inside a step (`Ctx::edit`,
   `Session::edit`), whose changes `engine::diff` records as typed ops. Lane A proposes: the end state counts
   `legacy_mut()` and `&mut Project` in the front ends (`openecraft`, `cli`, `openecraft-canvas`,
   `openecraft-session`, `website`, `openecraft-assistant`) and makes a `&mut Project` unobtainable outside a
   step (no `legacy_mut`, `Session.prj` read only), instead of rewriting every core helper as ops.

1. Upstream keeps a plain project readable by older versions (`BASE_FORMAT`, newer-data rule); arch/next writes one
   format (`FORMAT = 4`), so the sync dropped that rule and changed two upstream tests to `FORMAT`. Keep one format,
   or bring `BASE_FORMAT` back?
