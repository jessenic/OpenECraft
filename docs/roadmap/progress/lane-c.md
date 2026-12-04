# Lane C progress

Lane C owned roadmap [3.1](../plans/3-1-project-folder-store.md) (project folder store) PR 6 to 9, 1.18 and the
follow-ups of 1.21 (merged). Since 2026-12-03 it owns the JSON store: 3.24, the benchmark of plan 3.25, 3.28, 3.30,
3.25a, 3.26, 3.3 with 3.27, 3.14 ([README](README.md#json-store-only-decision-018)). When blocked it takes phase-3 items on files and sharing that no
open pull request claims. Pull requests go into `arch/next`, titled `[C] <item>: <title>`.

State on 2026-12-03.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 3.1 PR 1 to 4 | #18, #27, #23, #30 | | Merged (ProjectStore, callers, SQLite store, `.oecproj`) |
| 3.1 PR 5 | #38 | `feat/save-per-op` | Merged (arch/next `92d752c1`) |
| 3.1 PR 6 | #49 | `feat/crash-test` | Merged (arch/next `1b29b969`): kill test of `SqliteStore` only. The folder kill test is not done: `ProjectFolder::save` has no journal over several files, and reusing `storage/folder.rs`'s journal means widening its path confinement (new design). 3.1 done-when stays open |
| 3.1 PR 7 | #50 | `feat/oecz-folder` | Merged (arch/next `1b29b969`): archive version 3 of the folder files |
| 3.1 PR 8 | #51 | `feat/library-files` | Merged (arch/next `db3a6951`): forms, title blocks, plot frames, macros as `library/general/<kind>/<stem>.json`. Second review: write `library/` before `data/`, and `FOLDER_LAYOUT` 2 in `Name.oecproj` (not `storage::LAYOUT`, which released versions read) so older builds refuse a folder with library files |
| 3.1 PR 9 | #67 | `feat/folder-store-docs` | Merged (arch/next `87eefbdd`, train C7) |
| 1.18 | #20 | | Merged, done-when not met: 60 fps and picking under 1 ms not proven |
| 1.18 S1 | #52 | `feat/pick-bvh` | Merged (arch/next `a3dccd3c`). Picking through `Bvh::ray`: mean 0.53 to 0.54 us, max 8.7 us at 10,000 objects (was about 422 ms zoomed out). Picking half of the done-when met |
| 1.18 S2 | #66 | `feat/gpu-frame` | Merged (arch/next `9f2110d7`). Draws only the runs of objects in view; runs less than 2,048 vertices apart merge, and more than 64 runs or 70 % of the vertices fall back to one draw of the whole part. 10,000 boxes in build order: zoomed in 1 call, 69,768 of 120,000 vertices; zoomed out and any shuffled order fall back to the full draw (never worse than before). Follow-up: sort objects by space when the buffers are built to keep the saving. GPU frame time not measured (no headless GL): 60 fps still unproven |
| 1.18 S3 | #61 | `feat/paint-order` | Merged (arch/next `6aa355a4`). CPU projection at 10,000 boxes: zoomed in 2.9 ms (was 19), zoomed out 11.6 ms (was 422); 21.6 ms when rerun on the loaded machine during the train |
| 1.21 follow-ups | #69 | `feat/workspace-followups` | Merged (arch/next `63a994cf`, train C7). Code on arch/next already covered all five; this adds `App::restore_setup` (UI-free) and regression tests; dialog places stay untracked (CHANGELOG narrowed) |
| 3.1 PR 10 | #76 | `feat/folder-oecdb` | Merged (train of lane A). Not in it: `.oecz` v3 online backup, a command for `export_split` |
| 3.2 | #88 | `feat/store-suite` | Merged (train of lane A). One conformance suite over MemoryStore, SqliteStore and the project folder store (database and split files), foreign changes counted; loads and the CLI commit go through `ProjectFolderStore`; ratchets pin the remaining direct callers. Done-when partial |
| 3.2 PR 2 | #89 | `feat/store-engine` | Merged (arch/next `0f05c9ad`). Full saves, creation and save counts through `ProjectStore`; the `ProjectFolder` ratchet lists only the 2 archive callers. Not done: the split `.oecp` format (7 pinned callers) moves when `FolderStore` counts foreign changes, a later pull request of 3.2 |

## Next (README, "What each lane takes next")

JSON store only (README, decision 0.18 accepted 2026-12-03; order of 2026-12-03): 3.2 (#89) is merged; next 3.24 (3.1 PR 11, the folder back on its JSON files), the benchmark of [plan 3.25](../plans/3-25-readable-files.md) PR 6 (line format; the grouping key is decided: kind blocks), 3.28 (client numbers), 3.30 (file system layer), 3.25a; 3.26 after the last pull request of 2.3 ([plan](../plans/3-26-operation-journal.md)), 3.27 with 3.3 beside it; 3.25b after 2.2b. No new SQLite work. Between them: 3.17a, 3.18, 3.4, 3.13, 3.6, 3.7, 3.10, 3.14 and 1.4 (1.7 is folded into 5.17); phase-3 items needing 2.3 wait for its last pull request. Check upstream #337 (AI assistant, the open project over MCP) against 3.21 after lane A's upstream sync. Lane C no longer runs trains of its own: a reviewed pull request is queued with `git lanes ready <branch>`; this computer runs `git lanes watch` (2026-12-02: strongest, so it runs the trains of all lanes, at Idle priority) and builds without a shared `target-dir`.

Builds run one at a time with 2 jobs at idle priority (2026-12-02, the maintainer uses the computer).

## Notes

- Train C7 (2026-12-02, #67 and #69 onto the upstream sync, arch/next `9d9333bd`): first train with nextest, the shared
  target folder (since removed: it builds the wrong code, README) and rust-lld; 4,307 of 4,310 passed, the 3 i18n catalog failures were a misplaced cli entry, fixed by
  `tidy` (27 of 27 after). Both clippy lines: known warnings only.
- Merge train C1 (2026-12-02, #49 and #50): gates passed except three tests skipped because they hung for hours at
  almost no CPU while other builds ran: `panel_ui::tests::nothing_drawn_in_3d_clips_anything`,
  `panel_ui::tests::parts_placed_in_a_room_go_into_the_schematic_for_the_protective_device_chosen` (canvas) and
  `storage::tests::libraries_are_stored_by_name` (parts-server). Neither PR touches their code; rerun them on a quiet
  machine. Train C4 (#61): the full workspace run died once while `libraries_are_stored_by_name` ran (load);
  split reruns passed. Train C2 (#52) ran all three alone and in the full run: they pass (canvas ones in release in about
  30 s; `libraries_are_stored_by_name` needs `--bins`).

- 2026-12-02: parallel builds filled C: (98 %); the PR 7 fix and the first 1.18 S1 build stopped. Run at most two
  builds at once and delete `target/` of finished agent worktrees.

- 1.18 scoping (2026-12-02): the desktop draws on the GPU (`view3d.rs:214`, `gpu3d.rs`), which uploads the whole
  scene and has no cull; the CPU `project()` measured in #20 runs on the desktop only for a click or hover, so a
  zoomed-out click costs about 422 ms at 10,000 boxes. `pick_3d` scans projected faces; `paint_order`
  (`vec3.rs:132`) is all pairs.

- The project folder of PR 4 and 5 holds the split JSON files (`project.json`, `pages/`, `data/`), not
  `project.oecdb`: `openecraft-store-sqlite` has no caller yet. So PR 6 tests both the SQLite store and the folder
  save, PR 7 zips the folder files (no SQLite backup in `openecraft-core`, which stays wasm-clean) and PR 8 moves
  library items out of the project fields, not out of a database.

## Questions for the maintainer (asked one at a time at the end)

Questions 1, 2 and 4 (folder store, its journal, the kill done-when) are answered by decision 0.17 and 3.1 PR 10.

3. 1.18 needs a frame time measured on a real GPU. Can you run the desktop editor on a large layout and read the
   frame time (a measurement overlay can be added), or should 1.18 count as done on vertex counts and CPU cost?
   Recommendation: add a frame-time readout and measure once on your machine; EPLAN gives no fps figure either.

## 1.21 follow-ups (review of #36, not checked whether the fix covered them)

1. A monitor restore also applies the ribbon, workspace and navigator tab (`monitors_ui.rs` calls `apply_layout`);
   it should apply only the dock and pane windows.
2. Off Windows the fallback key uses `pixels_per_point`, so zooming or moving the window switches the setup; return
   early when `io::monitors()` is empty, or use `native_pixels_per_point`.
3. The main window's place is not stored or restored.
4. Project windows (1.20) are not restored.
5. Dialog places are not tracked: cover them or narrow the item and the CHANGELOG.
