# Progress and resume notes

Where the development of the roadmap stands, and how to pick it up again. Work happens on the fork
`Wildness7471/OpenECraft`, branch `arch/next`, one pull request per roadmap item. The maintainer approved code pull
requests into `arch/next` and asked to continue as if the target architecture were approved.

This file is the history up to 2026-12-01, when the work split into three lanes; the current state is in
[progress/README.md](progress/README.md).

## Merged into `arch/next`

| PR | Item | Change |
| --- | --- | --- |
| #3 | 1.22 | Text width factor tested on screen |
| #4 | 1.15 | Example projects on the Home page of the File tab |
| #5 | 1.1, 0.12 | Benchmark projects and speed limits in CI (`bench.yml`) |
| #6 | 1.13 | DXF / DWG blocks imported as symbols, attributes as tags |
| #7 | 1.12 | PDF/A-3b and PDF layers |
| #8 | 1.25 | Wire setting: warning per line instead of reconnecting moved devices |
| #9 | 1.23 | Layer manager |
| #10 | 1.8 | Cross-probing between schematic, layout, 3D, bill of materials and PLC |
| #11 | 1.9 | Print document opened safely on Windows |
| #12 | 1.5 | Per-page R-tree, object snaps |
| #13 | 2.1 | Hidden ObjectIds, file format 3 |
| #14 | 2.6 PR 1 | Units module |
| #15 | 1.10 | PLCnext Engineer export |
| #16 | 1.11 | Komax, Schleuniger, Rittal wire machine exports |
| #17 | 1.16 | Arrow keys in the ribbon, Add New in the pane menu |
| #18 | 3.1 PR 1 | `ProjectStore` trait, memory and folder backends |
| #19 | 1.17 | Command line with aliases, window and crossing selection, polar points |
| #20 | 1.18 | 3D view culls and orders only the equipment in view (done-when not met: 60 fps, picking under 1 ms not proven) |
| #21 | 1.19 | A page in a window of its own with the ribbon |
| #22 | 2.3 PR 1 | Operation vocabulary and engine skeleton |
| #23 | 3.1 PR 3 | `openecraft-store-sqlite` crate |
| #24 | 1.24 | Plot style tables (.ctb, .stb), colour, grey and black-and-white output |
| #25 | 1.14 | Section views, exploded views and dimensions on model view pages |
| #26 | 2.6 PR 2 | Property IDs, extended property definitions |
| #27 | 3.1 PR 2 | Every caller through `ProjectStore` |
| #28 | 2.3 PR 2 | `History` over the engine |
| #29 | 1.20 | Several projects open at once, each window naming its project |
| #30 | 3.1 PR 4 | Project folder and `.oecproj` |
| #31 | 2.6 PR 3 | Schema facade |
| #34 | 2.3 PR 3 | Write guard and the ratchet `legacy_writes.txt` |
| #36 | 1.21 | Workspaces per monitor setup (follow-ups in [progress/lane-c.md](progress/lane-c.md)) |
| #37 | 2.4 A1 | `openecraft-query` engine crate |
| #38 | 3.1 PR 5 | Saving per operation |
| #39 | 2.6 PR 4 | Typed values, unit-aware read and write |

## From here on: three lanes

Work continues on three computers, one lane each. State, claims, rules and the waiting questions are in
[progress/README.md](progress/README.md) and the lane files there. The workflow script is
[tools/phase-items.js](tools/phase-items.js).

## How the work runs

- One workflow per batch: build (Sonnet) in an agent-owned worktree, independent review, fix (Sonnet), push, pull
  request into `arch/next`. The build step continues from `origin/<branch>` when a `wip:` commit is there.
- Agents work on a local branch name of their own (`work/<key>`) and push `HEAD:<branch>`, because a branch checked out
  in another worktree cannot be checked out again.
- A hook blocks writing into another session's worktree; agents must use worktrees they own
  (`isolation: worktree`).
- Merging: a merge train in one agent-owned worktree merges the reviewed branches, resolves CHANGELOG and catalog
  conflicts (tidy example), runs the gates once and fast-forwards `arch/next`. GitHub then marks the pull requests merged.
- CI on the fork: macOS runners never start (jobs are cancelled after about 2.5 hours), so the gate is the Linux,
  Windows and web jobs. Every push ran CI twice (push and pull request); cancel the push runs of pull request branches.
- Known before this work: 3 clippy warnings on newer rustc (`epr/convert.rs:1286`, `app/harness_ui.rs:254`, `:260`) and
  a sometimes failing Windows test in `openecraft-client` (`credentials::windows`).
- Set `CARGO_INCREMENTAL=0` and delete `target/` after a push: parallel builds filled the disk twice.

## Questions waiting for the maintainer

Moved to [progress/README.md](progress/README.md#questions-waiting-for-the-maintainer).
