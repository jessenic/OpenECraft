# Schema evolution and versions

How the model changes without breaking files: forward-only upgrades, support window and the baseline format.

**In short:** files and versions only move forward. Old files always open after the user agrees to upgrade them; an
older app never opens a newer file ([D-R5](../roadmap/decisions.md#d-r5), as in EPLAN).

| Change | How it is done |
| --- | --- |
| Add a property or kind | A registry entry and a new version; values of a shipped property are moved into it by the upgrade step |
| Rename | A forward upgrade step |
| Remove | Move the data first |

Old operations are upgraded when read, never rewritten. Every line of the operation journal and of `history/` names
the version of its operation format (`"v"`), so a reader knows which upgrade steps to apply.

- **Forward only:** files are upgraded on open. This also fixes silent data loss: today's model drops unknown fields
  on save.
- **Old files always open:** upgrade steps are kept, plus a standalone converter for very old formats, because machine
  documentation must stay readable for years.
- **Baseline:** the format of the first release with this architecture is the start (`arch/next` writes format 4
  today). From then on every version
  only moves forward from the one before, and every later release can upgrade every file written since the
  baseline. Files from before the baseline are converted once, by the converter, on the way in.
- **Upgrade before opening:** a project in an older format asks the user to upgrade it to the current format. Yes
  makes a backup and upgrades it; no leaves it closed. A project in a newer format than the app is not opened at
  all, locally or on a server: the app names the version that wrote it and where to get it. Unknown fields of a
  newer file therefore never need to be kept.
- **Git:** the upgrade is a commit of its own ("Upgrade project to format N"), so the diffs of real work stay small.
  Everyone on the team then needs an app that reads format N; the merge driver refuses a file in a format newer
  than its own and tells the user to update the app, and the merge analysis ([3.31](../roadmap/phase-3-project-file.md#3-31))
  warns before a pull that brings a newer format.
- **Same version on a server:** a server, and the host of a shared session, accept only clients of their own
  version, and upgrade every project to their format before anyone opens it. Updating a team means updating server
  and clients together.
- **Support window:** each release is supported for a fixed period. Local installations get a warning when theirs
  ends, not a lock. Usage counts are anonymous and opt-in.
