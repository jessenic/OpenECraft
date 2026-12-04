# Progress: three lanes

The roadmap is built on three computers at once, each running one **lane**. They coordinate only through the fork
`Wildness7471/OpenECraft`: branch `arch/next` (the code), draft pull requests (claims) and the lane files in this
folder on branch `docs/architecture-first` (state and notes). The maintainer approved code pull requests and merges
into `arch/next` and asked to continue as if the target architecture were approved.

| Lane | File | Owns | When blocked, takes |
| --- | --- | --- | --- |
| A | [lane-a.md](lane-a.md) | [2.3](../plans/2-3-operations.md) to its last pull request, then [1.2](../phase-1-speed.md#1-2), [2.5](../phase-2-object-model.md#2-5) and [1.3](../phase-1-speed.md#1-3) (2026-12-03; [2.4](../plans/2-4-incremental-queries.md) A2 to C3 are merged); [2.45](../phase-2-object-model.md#2-45) (split of `openecraft-core`) and [2.46](../phase-2-object-model.md#2-46) (panes without `&mut App`), taken over from lane D | Phase-2 items on queries, the navigator and commands |
| B | [lane-b.md](lane-b.md) | [2.6](../plans/2-6-schema-registry.md) PR 5 to 9 (merged); paused 2026-12-03: #90, #92, then 2.2a, 2.7 and 2.2b after 2.3 | Phase-2 items on properties and units |
| C | [lane-c.md](lane-c.md) | The JSON store (2026-12-03): [3.24](../phase-3-project-file.md#3-24), the benchmark of plan 3.25, [3.28](../phase-3-project-file.md#3-28), [3.30](../phase-3-project-file.md#3-30), [3.25](../phase-3-project-file.md#3-25)a, [3.26](../phase-3-project-file.md#3-26), [3.3](../phase-3-project-file.md#3-3) with [3.27](../phase-3-project-file.md#3-27), [3.14](../phase-3-project-file.md#3-14) | Phase-3 items on files and sharing, phase-1 leftovers |

Lane D was retired on 2026-12-02 (there are three computers); its file [lane-d.md](lane-d.md) keeps its history.

The history before the lanes (PRs #3 to #39) is in [../progress.md](../progress.md).

## Read first: changes of 2026-12-02

Every lane rereads this README now and acts on its part before its next claim or train:

- **New 2026-12-03: decisions D-R1 to D-R10** ([review of the plan](../decisions.md#d-r)). Read them before the next
  claim: convert as you touch it instead of the spine (D-R3), the file lease on shares (D-R2), the merge analysis
  3.31 (D-R1), undo across sessions in 3.15 (D-R4), no opening of newer projects (D-R5), the later wave 6.19 (D-R7),
  the 500-page benchmark in every train (D-R8) and no SQLite conversion in 3.24 (D-R10). `Op::Legacy` is already
  removed on `arch/next` (`da7c3509`, #112). Follow-ups in code: lane A makes the guard of
  `conventions/tests.rs` count only real bypasses (helpers inside `Ctx::edit` exempt); lane B reopens 2.10 (refuse newer
  formats); lane C runs the 500-page benchmark of the `scale` example in every train (`lanes.py`, decision 0.12) and
  deletes `openecraft-store-sqlite` in 3.24. Plugin operations are item 2.47 (lane A, with 2.12).

- **JSON store only (decision [0.18](../decisions.md#d-0-18), accepted 2026-12-03).** Read
  [JSON store only](#json-store-only-decision-018) before claiming anything on storage, history, revisions or
  collaboration. The project is stored as JSON files; nothing new is built on `openecraft-store-sqlite` or on SQL.
  The JSON store items (3.1 PR 11 / 3.24, then 3.25, 3.26, 3.27) are open to claim. Run `git lanes update` once.

0. **New, do this first: one train for all lanes** ([coordination](#coordination-git-lanes)). No lane runs its own
   train or pushes `arch/next` any more.
   - **Remove `target-dir` from `~/.cargo/config.toml`.** A target folder shared by worktrees builds the **wrong
     code**: cargo names a workspace crate alike in every worktree and compares only times. Measured 2026-12-02 with
     cargo 1.100: worktree b ran the code of worktree a, without an error. A "passed" of a build in a shared folder
     may be of other code; the next full train run settles it.
   - Let a running train or build finish, then set up the computer:
     `git fetch && git show origin/docs/architecture-first:docs/roadmap/tools/lanes.py > lanes.py && python lanes.py setup A`
     (the own lane letter), delete that `lanes.py`, and leave `git lanes watch` running in a terminal.
1. **Once per machine** (before the next build):
   - `cargo install cargo-nextest --locked`.
   - Keep build caches: do not set `CARGO_INCREMENTAL=0`; build with `git lanes cargo …`. In the user cargo config
     (`~/.cargo/config.toml`) set `sccache` and `rust-lld.exe` where available ([Machine notes](#machine-notes)).
   - Pull `docs/architecture-first` and `arch/next`: `arch/next` now has `[profile.dev] debug = "line-tables-only"`,
     the nextest profile `quick` (`.config/nextest.toml`) and `changelog.d/` (#80).
2. **How items are built** ([rules 2 to 4](#rules-every-lane-follows), [fast loop](#fast-loop-and-full-gates-2026-12-02)):
   the workflow takes `size`, reviews with Opus, merges S items in one Opus round; trains take every ready pull
   request and run the full gates once; user-visible changes add `changelog.d/<key>.md`, not `CHANGELOG.md` lines.
3. **Lane A:** owns 2.45 and 2.46 (lane D retired) and the [upstream sync](#upstream-sync-2026-12-02-owner-lane-a),
   queued with `git lanes ready` like every other branch.
4. **Lane C:** 3.2 (#89) is merged; next 3.24 (3.1 PR 11: the folder back on its JSON files) and the order of
   [JSON store only](#json-store-only-decision-018).
5. **Lane B:** after the upstream sync, check 2.2 against upstream #352 (IEC 81346) before building it.
6. **All testing is local:** GitHub Actions stays off on the fork (its free minutes always ran out). The local full
   gates of the train are the gate of `arch/next`; never wait for or assume a CI run.
7. **Before anything goes upstream:** the [release checklist](#release-to-upstream-back-to-full-checks) puts every
   check back to the full bar.

## What each lane takes next

Added 2026-12-02 so that no lane runs out of work. When the items of the table above are merged or wait on another
lane, a lane takes the next row of its list below whose **Needs** are merged, claims it by rule 1 and adds it to its
lane file. Take the rows in order; skip a row that still waits and come back to it. An item without a plan in
[../plans/](../plans/) gets one first when it is size L or XL (a pull request of its own on `docs/architecture-first`,
split into pull requests like the four plans there); S and M items are one pull request each.

**Convert as you touch it** ([D-R3](../decisions.md#d-r3), 2026-12-03, replaces the spine rule): both ratchet files are
frozen; a domain item from 2.19 to 2.44 starts when its **Needs** are done and first converts the ratchet entries of the
areas it changes. The rows marked *after the spine* below may start on that rule; items of phase 3 that need 2.3 wait
for the last pull request of 2.3.

| Order | Lane A: operations, queries, commands | Lane B: properties, formats, units | Lane C: files, libraries, speed |
| --- | --- | --- | --- |
| 1 | finish [2.3](../plans/2-3-operations.md): remerge and queue #106, then #107, the remaining legacy writes, 2.3 last (remove `Op::Legacy`) (order changed 2026-12-03) | recheck and queue #90 (2.7 PR 2) and #92 (2.2a PR 1) | [3.24](../phase-3-project-file.md#3-24) (3.1 PR 11, [JSON store only](#json-store-only-decision-018)) |
| 2 | [1.2](../phase-1-speed.md#1-2) remove `track_as` and the per-frame `Index::build` (after 2.3 last); the benchmark gate of [1.1](../phase-1-speed.md#1-1) in the train | [2.2](../phase-2-object-model.md#2-2)a identifiers with hidden IDs (PR 2 to 4) | the benchmark of [plan 3.25](../plans/3-25-readable-files.md) PR 6 (line format) |
| 3 | [2.5](../phase-2-object-model.md#2-5) jobs API | [2.7](../phase-2-object-model.md#2-7) format language, PR 3 to 8 | [3.28](../phase-3-project-file.md#3-28) client numbers of working copies |
| 4 | [1.3](../phase-1-speed.md#1-3) analysis on worker threads, on 2.5; [2.4](../plans/2-4-incremental-queries.md) burn-down of `reads_everything.txt` by measured cost and the split of the "rest" input | 2.2b device tags (after 2.3; plan 2.2 PR 5 unblocks 3.25b) | [3.30](../phase-3-project-file.md#3-30) file system layer |
| 5 | [2.18](../phase-2-object-model.md#2-18) batches | [2.15](../phase-2-object-model.md#2-15) manual order | [3.25](../phase-3-project-file.md#3-25) 3.25a readable split files (plan PRs 1 to 4, 7) |
| 6 | [1.6](../phase-1-speed.md#1-6) WASM threads, on 2.5 | [3.23](../phase-3-project-file.md#3-23) settings levels | [3.17](../phase-3-project-file.md#3-17) 3.17a check on open and daily backup, [3.18](../phase-3-project-file.md#3-18) project IDs |
| 7 | [2.12](../phase-2-object-model.md#2-12) plugin extension points | [3.11](../phase-3-project-file.md#3-11) system dictionary (needs 3.4) | [3.27](../phase-3-project-file.md#3-27) open cache with [3.3](../phase-3-project-file.md#3-3) pages on demand (needs 3.25a; beside 3.26) |
| 8 | [2.16](../phase-2-object-model.md#2-16), [2.17](../phase-2-object-model.md#2-17) main functions, merged devices |  | [3.4](../phase-3-project-file.md#3-4) one file per library item, [3.13](../phase-3-project-file.md#3-13) content hashes |
| 9 | [2.11](../phase-2-object-model.md#2-11) results cache, one cache layer with 3.27 (needs 3.27) |  | [3.6](../phase-3-project-file.md#3-6) standards, [3.7](../phase-3-project-file.md#3-7) structured item numbers, [3.10](../phase-3-project-file.md#3-10) parts as files |
| 10 | [2.13](../phase-2-object-model.md#2-13), [2.44](../phase-2-object-model.md#2-44) WASM plugins, API surface |  | [3.14](../phase-3-project-file.md#3-14) storage speed, [1.4](../phase-1-speed.md#1-4) retained GPU scene |
| After 2.3 | | | [3.26](../phase-3-project-file.md#3-26) first (plan 3.26), [3.17](../phase-3-project-file.md#3-17)b, [3.25](../phase-3-project-file.md#3-25)b (after 2.2b), [3.29](../phase-3-project-file.md#3-29), [3.5](../phase-3-project-file.md#3-5), [3.8](../phase-3-project-file.md#3-8), [3.9](../phase-3-project-file.md#3-9), [3.12](../phase-3-project-file.md#3-12), [3.15](../phase-3-project-file.md#3-15), [3.19](../phase-3-project-file.md#3-19), [3.21](../phase-3-project-file.md#3-21), [3.22](../phase-3-project-file.md#3-22), [3.16](../phase-3-project-file.md#3-16) |
| After the spine | 2.19, 2.43, 2.20, 2.41, 2.34, 2.25, 2.33, 2.31, 2.40, then 2.21, 2.29, 2.30 | 2.36, 2.38, 2.35, 2.32, 2.37, 2.22, 2.23 (needs D-AG05), 3.20 | 2.26, 2.27, 2.28, 2.39, then 2.42 and 2.24 with lane B |

Lane A merges the pull requests of 2.45 and 2.46 right after a train, never in the middle of one: they move files
every lane touches. When phases 2 and 3 are merged, the lanes split
[phase 4](../phase-4-parity/README.md) by area file: lane A 03 to 10 and 25, lane B 11 to 15, 22, 28 and 28b, lane C 01,
02, 16 to 21, 23, 24, 24b, 26, 27 and 27b (the items of its *After phase 5* list wait for phase 5); phases 5 and 6 are split when phase 4 is half done. A lane that reaches the end of
its column takes the first free row of another column and says so on that lane's last pull request.

## JSON store only (decision 0.18)

Decision [0.18](../decisions.md#d-0-18) was accepted on 2026-12-03: the project is stored as split JSON files
([ADR 0015](../../adr/0015-json-project-store.md)); ADR 0014 and the database parts of ADR 0003 are superseded. The
pause of SQLite work that held from 2026-12-03 while 0.18 was open is now a standing rule.

**Not built** (do not claim; a running pull request stops and says so on the pull request):

- New code, schema or migrations in `openecraft-store-sqlite`, and new callers of `SqliteStore` or `rusqlite` outside
  the parts server. The crate stays built and tested until 3.24 cuts it down to the conversion of `.oecdb` folders;
  fixes that keep it compiling are allowed.
- Follow-ups of 3.1 PR 10 (`.oecz` version 3 with an online backup of the database, the `export_split` command).
- Anything on the `ops` or `snapshots` tables or on `backup.oecdb`. History (3.15), backups (3.17), revision
  snapshots (3.19) and branches (3.12) are built on the operation journal and the files, as their rows say.
- WAL, a database writer or SQLite on OPFS (3.14), Postgres (5.9), store capabilities or "SQLite only" features.

**Open now**, in this order (lane C, [What each lane takes next](#what-each-lane-takes-next)):

1. [3.24](../phase-3-project-file.md#3-24) (3.1 PR 11): the folder back on its JSON files, `.oecdb` folders
   converted on open, the new `.gitignore`.
2. The benchmark of [plan 3.25](../plans/3-25-readable-files.md) PR 6 at 500, 2,000 and 5,000 pages: the line
   format (the grouping key is decided: kind blocks).
3. [3.28](../phase-3-project-file.md#3-28) client numbers of working copies, then
   [3.30](../phase-3-project-file.md#3-30) the file system layer, then [3.25](../phase-3-project-file.md#3-25)a
   (3.25b after plan 2.2 PR 5).
4. [3.26](../phase-3-project-file.md#3-26) operation journal ([plan](../plans/3-26-operation-journal.md)), after the
   last pull request of 2.3 (the typed operations; lane A's #106 and #107 resolve their conflicts with `arch/next`
   first).
5. [3.3](../phase-3-project-file.md#3-3) with [3.27](../phase-3-project-file.md#3-27) (beside 3.26: both need only
   3.25a), then [3.14](../phase-3-project-file.md#3-14).

**Enforced by `git lanes`** ([../tools/lanes.py](../tools/lanes.py) `storage_pause`, while this section's heading is
here): `git lanes ready` refuses, and the train sends back, a branch that adds SQL statements, a new file of
`openecraft-store-sqlite` (its tests excepted) or a new use of `rusqlite`, `SqliteStore` or the crate outside the crate
and the parts server. Removing SQLite code passes (the check counts what a branch adds). A fix that only keeps the
store compiling, or the conversion of `.oecdb` folders of 3.24, passes with a commit line `Storage-pause: <why>`,
which the train prints. The heading `## Storage pause` of before is still recognised; computers run `git lanes update`
once so that their copy knows the new heading.

**Rules of the store** (reviews check them):

1. Nothing above `ProjectStore` names a store: no `rusqlite`, no SQL, no file paths of the split format outside
   `storage`, `store` and `openecraft-store-sqlite`.
2. A store holds the current state and the operations not yet folded into it, keyed by ObjectId. History,
   revisions, branches and locks are designed on operations and IDs, never on files.
3. A feature that seems to need a database is built on the files, the journal and in-memory indexes; if it cannot
   be, write down why on the pull request and stop. SQLite may only be a rebuildable cache or index in `.cache/`.
4. Derived data (connections, netlists, report tables, full tags) is never stored.
5. Every store passes the same conformance suite; a new store test goes into the suite, not into one store.

## Upstream sync (2026-12-02, owner: lane A)

The fork's `master` now equals upstream `nilres/OpenECraft` master (`701aa58c`, fast-forwarded after all three gates
passed). `arch/next` lacks 19 upstream feature commits since `fe9b5020` (30 November), about 23,500 lines. Lane A
owns merging them, because most conflicts are in its code.

- **How:** one merge train between trains, in its own worktree: `git merge origin/master` into `origin/arch/next`,
  resolve, run the three gates, push. Since `git lanes`: queue the sync branch with `git lanes ready`; nobody pushes into
  `arch/next` while it runs.
- **Conflicts** (trial merge on 2026-12-02 before train 11, 46 files): `history.rs` (6 hunks), `conventions/tests.rs`,
  `reports.rs`, `pdf.rs`, `index.rs`, `ops.rs`, `netlist.rs`, `structure.rs`, `model.rs`, `archive.rs`, `cli/src/session.rs`,
  `cli/src/tools/*`, `builtin/pages.rs`, `builtin/drawing.rs`, `pane_windows.rs`, `ribbon.rs`, editor `app/*`,
  `docs/plugins.md` in four languages, `docs/architecture.md`, `Cargo.toml`, `CHANGELOG.md` (rule 4).
- **Resolve toward the target architecture, not toward upstream:** writes go through `Session::edit` and operations,
  history stays the engine's, storage goes through `ProjectStore`, reads of checks and reports through queries.
  Upstream's new direct writes raise `legacy_writes.txt` (and `reads_everything.txt`) only with a commit that names
  them; the 2.3 PR of their area converts them. Upstream features stay working: their tests pass unchanged.
- **Roadmap overlaps to record after the merge** (lane A notes them in its lane file, the owners adjust their items):
  upstream #352 (IEC 81346 letter codes, aspects, levels, types) covers part of 2.2, lane B;
  #360 (macros from the command line and MCP) and #376 add commands that 2.3 PR 7 to N convert, lane A;
  #337 (AI assistant in the editor, the open project over MCP) touches 3.21 and the automation items, lane C checks.
- **From now on:** after each upstream release or about weekly, the maintainer fast-forwards `master`, and lane A
  merges it into `arch/next` in its next train, so the gap stays small.

## Rules every lane follows

1. **Claim before building.** Open a draft pull request into `arch/next` titled `[A|B|C] <item>: <title>` with a
   `wip:` commit, before any agent starts. Check the open pull requests first (`gh pr list --repo
   Wildness7471/OpenECraft --state open`): an item with an open pull request belongs to that lane. Never build an
   item another lane owns; ask on its pull request instead.
2. **One pull request per item**, built with [../tools/phase-items.js](../tools/phase-items.js) (Workflow tool;
   args `[{key, branch, item, spec, size}]`): a Sonnet build in an agent-owned worktree, then an **Opus review**. M,
   L and XL items get a Sonnet fix after it; S items are reviewed and fixed by the same Opus agent, one round less.
   Opus reviews because a missed bug costs a train: every finding it catches saves a full gate run later.
3. **Queue, do not merge.** When a pull request is reviewed, fixed and no draft: `git lanes ready <branch>`. The
   strongest computer that is on merges the queued branches of **all** lanes in one train with one run of the full
   gates ([coordination](#coordination-git-lanes)). Nobody else pushes `arch/next`, also not for the upstream sync
   or file moves. Never force-push.
   A queued branch is frozen: a push to it sends it back. Leave its conflict events of Auto-fix alone; if a push is
   needed, run `git lanes ready` again after it.
4. **Conflicts:** a user-visible change adds a fragment `changelog.d/<branch-key>.md` (one or more `- **…**`
   bullets as in `CHANGELOG.md`) instead of editing `CHANGELOG.md`, so pull requests no longer conflict there;
   an older branch that edited `CHANGELOG.md` keeps both entries. Catalog `.tsv` files take both lines and run
   `cargo run -p openecraft-i18n --example tidy`; `[workspace] members` keeps both.
5. **Write guard (2.3 PR 3):** new direct writes to the project fail the ratchet
   `openecraft/src/conventions/legacy_writes.txt`. Route new writes through `Session::edit`; raise a count only
   with a commit that says why.
6. **Update your lane file** on `docs/architecture-first` after each claim and each merge (small commit, pull with
   `--ff-only` first). Only edit your own lane file; shared notes go in this README by a separate commit.
7. Commit as `240749296+jarrett-meyer@users.noreply.github.com`. Never post on the upstream `nilres/OpenECraft`.

## Coordination: `git lanes`

[../tools/lanes.py](../tools/lanes.py) (tests: `python docs/roadmap/tools/test_lanes.py`). Its state is one file on
branch `lane-coord`, changed by plain fast-forward pushes only, so two computers can never both win. The fork is
public: the state holds no computer names, paths or logs.

| Command | What it does |
| --- | --- |
| `git lanes watch` | Leave it running in a terminal on every computer. Gives a sign of life every 15 minutes and runs the trains while this is the strongest computer (memory first, then cores). When that one is off for 45 minutes, or out of memory or disk, the next strongest takes over |
| `git lanes ready <branch>` | Queues the branch at its present commit. Refuses a draft, a conflict with `arch/next`, and a branch that contains another pull request that is not queued |
| `git lanes wait <branch>` | Ends when the branch was merged or came back: run it in the background and go on with the next item |
| `git lanes status` | Who runs trains, the queue, what was merged and what came back with the reason |
| `git lanes cargo <args>` | **Every** build, test and clippy run of a lane, also by agents. Runs one build per 16 GB of memory at a time, the train's included, and keeps worktrees apart. Plain `cargo run` for a window that stays open |
| `git lanes update` | Takes the newest script |

A train merges the queue in order, keeps both sides of catalogs and `CHANGELOG.md`, runs `tidy`, then the full gates.
A failing test is run again alone (flaky); if it fails again, the train finds the branch by bisection with only that
check, sends it back and goes on with the others. Code that already passed is not tested again. If `arch/next` itself
fails, no branch is blamed and trains wait until it is fixed: that one fix is pushed by hand.

## Fast loop and full gates (2026-12-02)

Run every `cargo` line of this table as `git lanes cargo …`.

The three gates of AGENTS.md stay the bar for `arch/next`, but they run once per train, not after every edit:

| Step | Runs | Gates |
| --- | --- | --- |
| Build and fix agents, while working | after each change | `cargo nextest run --workspace -E 'rdeps(<changed crate>)'` (the changed crates and the crates that use them; build the whole workspace, since `-p` changes the dependency features and rebuilds them); `cargo clippy --workspace --all-targets` |
| Build and fix agents, before pushing | once | `cargo nextest run --workspace --profile quick` (all tests except the slow ones of `.config/nextest.toml`), both clippy lines |
| Merge train | once per train | the full gates: `cargo nextest run --workspace` (or `cargo test --workspace`) including the slow tests, both clippy lines |

A pull request whose quick run passed but whose train run fails goes back to its lane with the failing test.

The speed budgets of [1.1](../phase-1-speed.md#1-1) are not a gate yet (2026-12-03): with CI off, no step runs
`cargo bench -p openecraft-analysis --bench speed`, and its limits are far above the budgets. 1.1 adds it to the
train's gates with ratcheted limits.

## Machine notes

- **Keep build caches.** Do not set `CARGO_INCREMENTAL=0`. `git lanes cargo` keeps the builds in
  `~/openecraft-slots/<n>` (the train in `train`, or `git config openecraft.trainTarget <folder>`) and reuses the
  dependencies over worktrees; **never** set a shared `target-dir`. `target/` folders of finished worktrees and the old
  `C:/cargo-target` can go. A train needs 40 GB free. Where installed, use `sccache`
  (`[build] rustc-wrapper = "sccache"`). `arch/next` builds tests and debug programs with line tables only (`[profile.dev]`). Measured
  2026-12-02 on 4 cores: rebuilding the test binaries after an edit of `openecraft-core` takes 32 s instead of
  193 s, a cold build 767 s instead of 889 s, `target/` 14 GB instead of 22 GB.
- **Faster linking:** on Windows set `[target.x86_64-pc-windows-msvc] linker = "rust-lld.exe"` in the user cargo
  config; on Linux use `mold` (`-C link-arg=-fuse-ld=mold`). Machine settings, not committed.
- **nextest:** `cargo install cargo-nextest --locked` once per machine.
- Known warnings (not new): `epr/convert.rs:1286`, `app/harness_ui.rs:254` and `:260`. Known flaky on Windows:
  `credentials::windows::tests::all_store_operations_wait_for_the_same_target_lock` (rerun alone).
- The slow tests (over a minute each, measured 2026-12-02 on 4 cores: the canvas test binary takes 618 s, core 282 s)
  are listed in `.config/nextest.toml`; the quick profile skips them, the train runs them.
- Windows: if git says "dubious ownership" (Entra ID migration), take ownership of the repository folder
  (`takeown /F <repo> /R /D Y`); do not add a `safe.directory` exception. If Smart App Control blocks cargo build
  scripts, it has to be switched off.
- No CI on the fork: GitHub Actions is off by choice (the free minutes ran out every time). All gates run on the lane
  machines; a lane that can, runs the Linux gates in WSL from time to time, since the lanes run on Windows.

## Release to upstream: back to full checks

Everything above trades checks for speed inside the fork. Before anything goes to `nilres/OpenECraft` (a pull
request of a finished item, or `arch/next` as a whole), the release branch is put back to the full bar and must
pass all of it:

1. Merge the latest upstream `master`; resolve and keep upstream's features working.
2. `python changelog.d/assemble.py`: the fragments go into `CHANGELOG.md` under the unreleased version and are
   deleted; read the result as release notes.
3. A clean build: `cargo clean`, no shared target folder, no `sccache`, no linker overrides.
4. The three gates of AGENTS.md exactly as written (`cargo test --workspace`, not nextest, so nothing is filtered),
   run locally on Windows and on Linux (WSL or a Linux machine), plus `cargo bench -p openecraft-analysis --bench speed`.
5. macOS: run the gates on a Mac if one is available; otherwise say in the upstream pull request that macOS was not
   tested, so the maintainer's own checks cover it. Build the packages locally with the installer scripts
   (`docs/releasing.md`) for the platforms at hand.
6. An Opus review of the whole diff against upstream `master`, read by a person, with every finding fixed or
   answered.
7. `legacy_writes.txt` and `reads_everything.txt` reviewed: every count above upstream's is explained in the pull
   request.
8. Upstream's rules hold: AGENTS.md, the clean room pledge, translations in the four languages, docs in four
   languages, no fork-only tooling left in the diff that upstream did not ask for.

## Questions waiting for the maintainer

Asked one at a time, each with an explanation, a recommendation and what EPLAN does:

1. The 14 rows marked as left out of the roadmap (groups A to D; EEC formats; EEC diagram editor).
2. [D-AG05](../decisions.md#d-ag05): how the content of a switched-off project option is kept.
3. [0.12](../decisions.md#d-0-12): review of the content of the generated benchmark projects.
4. Confirm the provisional defaults [P-1 to P-7](../decisions.md#provisional-defaults).
5. Whether to merge PR #2 (`docs/architecture-first` into `docs/roadmap`).
6. The limits of the 5,000-page benchmark, which were extrapolated, not measured.
