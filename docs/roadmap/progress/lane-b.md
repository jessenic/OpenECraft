# Lane B progress

Lane B owns roadmap [2.6](../plans/2-6-schema-registry.md) PR 5 to 9 (schema registry: property rows, resolution
chain, property paths, editor and reports on the registry, library files). When blocked it takes phase-2 items on
properties and units that no open pull request claims. Pull requests go into `arch/next` on the fork, titled
`[B] <item>: <title>`.

State on 2026-12-03: unpaused. #90, #92, #111, #114 and #115 are merged (2.2a is done), #116 (released pages
through a new revision, question 12) is merged; now 2.7 PR 3 to 8, then 2.2b after the last pull request of 2.3.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.6 PR 5 | #40 | | Merged (arch/next `0750741a`) |
| 2.6 PR 6 | #54 | | Merged (arch/next `67712690`) |
| 2.6 PR 7 | #53 | | Merged (arch/next `0750741a`; #41 closed, superseded by #53 after a squash) |
| 2.6 PR 8 | #56 | `feat/prop-ui` | Merged (`60adec9b`) |
| 2.6 PR 8 follow-up | #68 | `feat/prop-filters` | Merged (arch/next `0620c016`) |
| 2.6 PR 9 | #32 | | Merged (arch/next `1c129132`) |
| 2.9 | #33 | | Merged (arch/next `1c129132`) |
| 2.10 | #55 | | Merged (arch/next `67712690`); unknown fields kept at eight levels, `convert` tool, fixtures |
| 2.10 follow-up | #60 | `feat/newer-read-only` | Merged (`60adec9b`) |
| 2.14 | #62 | `feat/prop-overrides` | Merged (arch/next `0620c016`) |
| 2.8 PR 1 | #78 | `feat/prop-arrangements` | Merged (arch/next `0620c016`); every placement setting of an arrangement, drawn through `Draw` |
| 2.8 PR 2 | #83 | `feat/prop-arrangement-library` | Merged (arch/next `2fb973b5`), 2.8 is complete; the 16 further languages lack its new texts |
| 2.7 PR 1 | #84 | `feat/format-core` | Merged (arch/next `6029688d`): language core in `openecraft-base`, suite, step budget ([plan](../plans/2-7-format-language.md), 8 PRs) |
| 2.7 PR 2 | #90 | `feat/block-formats` | Merged (arch/next `c87a0165`) |
| 2.2a PR 1 | #92 | `feat/tag-fields` | Merged (arch/next `bf27b378`) |
| 2.2a PR 2 | #111 | `feat/structure-segments` | Merged (arch/next `ed8ead02`); file format 5 |
| 2.2a PR 3 | #114 | `feat/structure-refs` | Merged (arch/next `a901ed55`); file format 6, opening 1,000 pages +1.7 % for all of 2.2a so far |
| 2.2a PR 4 | #115 | `feat/structure-holders` | Merged (arch/next `7e39339a`); file format 7 |
| Released pages through a revision (question 12) | #116 | `feat/released-revision` | Merged (arch/next `fce733ab`); first slice, no format change |
| 2.7 PR 3 | #117 | `feat/format-compile` | Claimed (draft) 2026-12-03, building |
| 2.2 | | | Planned ([2-2-structure-identifiers.md](../plans/2-2-structure-identifiers.md)), 2.2a (4 PRs, identifiers with hidden IDs) under way, 2.2b (5 PRs, device tags) after 2.3 |
| 2.6 PR 4 | #35 | | Closed: duplicate of #39 (lane A), which is merged |

## Notes

- 2.6 PR 9 is smaller than planned: export / import of the property library and `Library::merge` by ID landed with
  #26 and #31. It adds definitions carried by macros and the project setting *Property definitions of inserted
  macros* (ask, take over, do not take over); the editor writes it through `Session::edit`, the core and API
  functions that take the project are listed in `legacy_writes.txt` (macros.rs 3, builtin/management.rs 12).
- Left for 2.6 PR 5 (review of #39 / #35): `define` should normalise a custom property's default through `check` so
  the text API never mixes units; redefining a custom `Real` with a new `unit_group` reads old values as SI.
- 2.9 review nits not done: the lead says "where its value comes from" but no page shows the `fallback`; the 16
  further website catalogs lack the new texts.
- The first builds of 2.6 PR 9 and 2.9 ran while Windows Smart App Control blocked cargo build scripts; it is off now.
  Full workspace test runs on this machine (16 GB) failed with "invalid metadata" under memory pressure; lane B
  runs the tests one package at a time with `-j 6`.
- Lane B commits before 2026-12-01 20:00 carry the `Wildness7471` noreply address; later ones the lane identity.
- 2026-12-02: the train of #62, #68 and #78 passed all 4,388 tests and both clippy runs and is merged. Before that,
  builds failed with a full disk (old worktree `target` folders, 109 GB) and with rustc out of memory.
  `OneDrive.Sync.Service` held 32 GB of committed memory; the maintainer shut it down. Lane B runs one build at a time.
- Two workspace test builds failed with `unresolved import openecraft_api::output` in the shared `target-dir`.
  Suspected, not proven: worktrees of different commits overwrite each other's artifacts there when they build at
  the same time. The train used its own `CARGO_TARGET_DIR`.

- 2.7 PR 1 (#84): the five notes from reading and the nine findings of the Opus review are fixed. Left open: templates
  deeper than 80 levels and formats deeper than 64 are refused, flat `+` and `&` chains count too (the old template
  parser had no limit). Lifting it needs left chains evaluated, printed and dropped in a loop.

- 2.2 checked against upstream #352 (on `arch/next` since the sync), by reading: #352 brings letter codes, the aspects
  `==` and `#`, identifier levels with a rename that takes the levels below along, and type designations. It does not
  touch how identifiers are stored: pages still hold `function` and `location` as text, `Project.devices` is keyed by
  the tag text and placed objects carry `tag: String`. The done-when of 2.2 (no tag stored as text) is still open
  in full, and its reach makes it larger than the M in the roadmap: it gets a plan first, built on
  [standards.md](../../architecture/standards.md) and #352's aspects and levels.

- 2.2a PR 3 (#114) is smaller than its plan text: in memory the identifiers stay texts, only the store form holds row IDs
  (`Page.function` and the other aspects, structure boxes), translated when a project is written and read. Each
  identifier has exactly one row per aspect (#111), so both ways are exact, and text and ID cannot drift apart: no
  `StructureRef` in memory, no `names::refresh`, no ratchet, no hook in `engine/`. It depends on question 7 (first
  option). Left for PR 4 or later: a merge that follows a rename of the other side by ID, and a persisted operation
  log (3.26), whose ops would still hold texts.
- #114 departs from decision 14 of plan 2.2: a format 5 build refuses a format 6 file (an identifier field is an object
  there, `{"id": 17}`) instead of opening it read-only without structure. The maintainer confirmed
  that (question 8). Known gap: when one branch drops a row nobody used any more and the other branch begins to use it,
  git merges cleanly, the page reads `?<id>` and `openecraft verify` reports it.
- 2.2a PR 4 (#115): `RenameSegment` is an operation in `engine/` (lane A reviews it); a merge of two identifiers stays
  expressed by the ordinary typed ops, which undo exactly. A rename that moves a level to another parent adds or
  drops parent rows through the `sync_structure_ids` fixup of the command, not in the operation; a test checks that
  it undoes and redoes exactly. Speed: opening 1,000 pages against `6e434c8e` (before 2.2a), ten alternating runs
  each: +1.4 % over the six quiet pairs, -1.6 % over all ten, earlier rounds +1.4 % to +3.5 %. The run-to-run spread
  (5.8 to 7.4 s) is larger than the difference, so the 3 % limit is likely met but not shown cleanly.

- Released pages (#116): the refusal is one typed `Refusal`; the command line and MCP take `start_revision`, the
  host handles the yes once (draft revision, unlock only those pages, rerun, one undo step). Subproject pages are
  told apart by `subprojects.children` with `out`, so no format change. The editor prompts for renames of devices,
  cables and structure levels and for letter codes.

### To do beside the items (noted at the pause of 2026-12-03)

- Released pages, rest of #116: `delete_page`, generated pages of `config.rs`, `report_blocks`, the `cli/` tools that
  are not commands; in the editor the prompt for table cells, the properties panel and the symbol dialogs.

1. Formats (#90) store their bindings with the `u32` `PropId`. The upgrade of property IDs to ObjectIds (plan 2-6, *Later*)
   has to rewrite these bindings too.
2. Build the answer to question 12: a way to change released pages through a new revision (a pull request of its own).
3. A pull request for the answers to questions 4 and 5: blanks pass through calculations, `#ERROR` instead of `#ERR`,
   deleting a property in use is refused, formats are checked when saved, the step budget is a project setting. Then
   the format suite on `wasm32-unknown-unknown` (1) and the conversion of template formulas (6). `fancy-regex` (2)
   comes with 2.7 PR 6.
4. For lane A: #92 changes `rename_device`, `rename_cable`, `check_tag` and `check_renamed_tag` in `ops.rs`;
   `PropRef::PAGE` has no `==` and no `#` (found by reading).

## Questions for the maintainer

**Open:** none; 1 to 12 are answered. The maintainer answers them one by one; an earlier note that all were
answered was wrong. Work already running uses the first option and is changed where an answer differs.

From the [2.7 plan](../plans/2-7-format-language.md#open-questions-for-the-maintainer); lane B builds with the
first option until answered.

1. Format suite on the web: `wasm32-wasip1` with `wasmtime`, or `wasm-bindgen-test` on `wasm32-unknown-unknown`?
   **Answered 2026-12-02:** on `wasm32-unknown-unknown` too, beside the run of #84 on `wasm32-wasip1` with Node.
2. Regex backreferences and look-arounds: out of 2.7 (later `fancy-regex`), or drop them from `properties.md`?
   **Answered 2026-12-02:** add them now (2.7 PR 6, `fancy-regex`, backtracking counted against the step budget). The
   maintainer also expects that a value is only calculated when it is needed to be shown, and only that calculation.
3. Plugin functions in formats: leave to 2.12 (lane A), or build in 2.7?
   **Answered 2026-12-02:** leave them to 2.12.
4. Step budget: fixed 10,000 steps, or a project setting with a maximum?
   **Answered 2026-12-02:** a project setting with a maximum (default 10,000). #90 builds the fixed budget and needs this added.
5. Error values: `#ERR` with the message in the tooltip plus a check finding, or an empty value?
   **Answered 2026-12-02 (maintainer's own words):** "We should prevent this by only allowing properties to be deleted
   if they are never used. The format should be checked in a way that we know 100%that it can't fail". So: deleting a
   property that something uses is refused, and a format is checked when it is saved.
   On failures that depend on the data: "Well if something isn't filled out it should be blank. Errors should show
   #ERROR. But our operations should handle blanks". Lane B reads this as: an operation with a blank value gives a
   blank, `join` skips blanks, a real error (division by zero) shows `#ERROR` (not `#ERR`). The language of #84 gives
   an error for a calculation with an empty value and has to change; #90 refuses deleting a property in use.
6. Template formulas: keep the template dialect, or convert stored ones once through `archive::convert`?
   **Answered 2026-12-02:** convert them once. This needs a pull request of its own: the dialect of #84 stays until every
   stored formula, in templates outside projects too, is converted with the same result as before, proven by tests.

From the [2.2 plan](../plans/2-2-structure-identifiers.md); lane B builds with the first option until answered.

7. "No tag stored as text": the saved forms only, with the text derived in memory, or no text field in memory either?
   **Answered 2026-12-03:** IDs in the files, text in memory (the first option).
   How the maintainer sees it: a name is stored in one place, so a rename changes one spot in the files, and who reads
   the files alone looks the ID up. The text in memory is a calculated cache, and the dependency tree calculates it
   again only when a name it comes from changes. Lane B reads this for 2.2b as: the cache is never saved, and a refresh
   after an operation touches only the tags that depend on what changed, not the whole project.
8. Older versions: no text copy (they open the file read-only, without structure), or a copy that breaks the done-when?
   **Answered 2026-12-03:** neither: older versions refuse the file, as #114 does. This replaces decision 14 of plan 2.2.
   Reason: v0.1.4 does not open a newer format read-only (read in its code, not tried), so a save there would drop the
   structure. 2.2b keeps to it: a new file must never open in an older version with its tags missing.
9. Page codes such as `&EFS`: stay text until 4.6, or become segments now?
   **Answered 2026-12-03:** they stay text until 4.6.
10. 2.2b: a step of its own right after 2.3, or part of 2.19?
    **Answered 2026-12-03:** a step of its own right after 2.3.
11. Roadmap: 2.2 stays for 2.2a and 2.2b gets an item of its own, or one row of size L?
    **Answered 2026-12-03:** one row of size L, as the roadmap has it.
12. Renaming an identifier used on released pages: allowed and listed, or refused as for a single device?
    **Answered 2026-12-03:** allowed, the pages are listed, and the next revision is started. The maintainer wants this
    for every edit of a released page, also of a single device: do not just refuse. Say that the page is released and
    let the user start a revision that keeps what the released page looks like, make the change and possibly release
    again. Lane B's proposal, not built, next after #115 and before 2.7 PR 3 (maintainer, 2026-12-03; near [F19.5](../phase-4-parity/19-revisions.md#f19-5)):
    - One prompt names the released pages an edit would change and offers the next revision. Yes keeps the released
      state (a page locked without a revision gets a snapshot first), starts the next revision as a draft, unlocks
      only the pages named and makes the edit, all as one undo step. Releasing again is the existing step.
    - The command line and MCP get a parameter for that yes; without it the refusal names the parameter.
    - Pages of subprojects are locked for another reason (`subproject.rs`): no prompt unlocks them.
    - Today `revision::create` releases at once without an approval workflow, so starting a draft needs a way of its own.
