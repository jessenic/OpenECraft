# Lane D progress

**Retired 2026-12-02.** There are three computers, so lane A owns 2.45 and 2.46 from now on and records
them in [lane-a.md](lane-a.md). The history below stays as it was.

Lane D owns roadmap [2.45](../phase-2-object-model.md#2-45) (split of `openecraft-core`) and
[2.46](../phase-2-object-model.md#2-46) (editor panes without `&mut App`). It runs on the computer of lane A, in a
session of its own; since 2026-12-02 lane A's session runs it. Pull requests go into `arch/next`, titled `[D] <item>: <title>`.

State on 2026-12-02.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.45 PR 1 | #45 | `refactor/core-base` | Merged with lane A's train 8 (arch/next `75cc99bb`), all three gates green |
| 2.45 PR 2 | #65 | `refactor/core-formats` | Merged, train 11 (arch/next `6e9b236b`); `openecraft-formats`; clean `cargo check -p openecraft-core` 47 s before, 38 s after (noisy machine): output and exchange formats (`dwg`, `export3d`, `pdf` hold `acadrust`, PNG and the fonts); also pins the rules among the modules of `openecraft-base` |
| 2.45 PR 3 | | | After PR 2: analysis with checks and reports |
| 2.46 | | | After the editor's part of 2.3 PR 6 to N |

## Notes

- Every pull request of 2.45 moves files and changes no behaviour. It merges after a train of the other lanes, never
  in the middle of one: lane A asked for 2.45 PR 1 after #42 to #44.
- Measured on `arch/next` (2026-12-02): `acadrust`, `png` and the font crates are used by `dwg.rs`, `export3d.rs`,
  `pdf.rs` and `raster.rs` only; the parts server does not use `openecraft-core` at all.
- Clean `cargo check -p openecraft-core` (CARGO_INCREMENTAL=0, this PC): 49 s before PR 1 (`1c129132`), 46 s after
  (`75cc99bb`). Mostly dependencies; the split pays off when core itself changes, which this does not measure.
- Open in PR 1: the rules among the 16 moved modules (xlsx only xml and zip, table only params, wallscan only
  raster) are no longer pinned by `CORE_RULES`; `read_zip_limited` became `pub`. Pin them in PR 2.
