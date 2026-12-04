export const meta = {
  name: 'phase-items-isolated',
  description: 'Implement roadmap items on arch/next in agent-owned worktrees: build, review, fix, PR',
  phases: [
    { title: 'Build', detail: 'own worktree per item, implement with tests, push branch', model: 'sonnet' },
    { title: 'Review', detail: 'independent Opus review of each pushed branch; S items are fixed in the same step', model: 'opus' },
    { title: 'Fix', detail: 'apply findings, push, open PR (M, L, XL items)', model: 'sonnet' },
  ],
}

// args: [{key, branch, item, spec, size}]; size is S, M, L or XL (default M).
const ITEMS = args
const small = (it) => (it.size || 'M') === 'S'

const COMMON = (it, model = 'Sonnet') => `You are implementing one roadmap item in the Rust workspace OpenECraft (an EPLAN-style electrical CAE editor). Follow AGENTS.md strictly (tests in separate tests.rs files, translations in all four required languages via the catalog and the tidy example, glyph rule, plugin/registry rules, editor commands need a place in the ribbon, no plain string literals in widgets, cfg(target_arch) only in openecraft-ui io.rs and main.rs, a changelog fragment changelog.d/${it.key}.md with the bullets of a user-visible change, never an edit of CHANGELOG.md). Other agents work on other items in parallel on sibling branches; keep the change focused.

You run in your own git worktree (your current directory). Work only there; never write into other worktrees. Write files with the Write/Edit tools.

The item: ${it.spec}

Before designing, check whether upstream already built part of it (grep the code, \`git log --oneline -i --grep\`). Architecture context: \`git show origin/docs/architecture-first:docs/architecture/README.md\` and the plans in \`git show origin/docs/architecture-first:docs/roadmap/plans/\`. Do not implement later roadmap items; make the smallest complete change. If the item is already done, write tests proving the done-when and say so. If the item is too large for one PR, do a complete first slice and list the rest in your report.

Builds: run every cargo command of these instructions as "git lanes cargo ..." (for example git lanes cargo clippy --workspace --all-targets). It waits until this computer has room for a build and keeps the code of the worktrees apart; never set a shared target folder and do not set CARGO_INCREMENTAL=0.
While working: cargo nextest run --workspace -E 'rdeps(<crate you changed>)' (not cargo test -p, which rebuilds the dependencies with other features); cargo clippy --workspace --all-targets.
Before pushing (run them, do not skip): cargo nextest run --workspace --profile quick (cargo test --workspace if nextest is missing); cargo clippy --workspace --all-targets; cargo clippy -p openecraft -p openecraft-parts-manager -p openecraft-website --target wasm32-unknown-unknown. No new warnings. The slow tests skipped by the quick profile run in the merge train; if your change touches their code (panel 3D, routing, samples), run them too.
Commits: small logical commits, imperative summary, short body, ending with "Co-Authored-By: Claude ${model} 5.5 <noreply@anthropic.com>".`

const BUILD = (it) => `${COMMON(it)}

Setup first: git fetch -q origin && (git checkout -B work/${it.key} origin/${it.branch} || git checkout -B work/${it.key} origin/arch/next)
If origin/${it.branch} existed, it holds a "wip:" commit of an earlier build agent that stopped before finishing: read it (git show HEAD), keep what is right, finish it, and merge origin/arch/next if it moved.
Implement with tests, run the gates, commit, then push: git push origin HEAD:${it.branch}
Return: branch, design summary, files changed, exact gate results, anything not done.`

const REVIEW = (it, built) => `Review a change for roadmap item ${it.item} of OpenECraft. Implementer's report:
---
${built}
---
Run \`git fetch -q origin\` then read \`git diff origin/arch/next...origin/${it.branch}\` (read-only; do NOT edit files). Read AGENTS.md.
Check: real bugs and edge cases, data loss, old project files still loading, whether the done-when is truly met (${it.spec}), AGENTS.md rules (test layout, 4-language catalog sorted, glyphs, plugin/registry and ribbon rules, cfg confinement, CHANGELOG), needless complexity. Report only real problems with file:line, what is wrong and the fix; or "no findings".`

const FIX = (it, review) => `${COMMON(it)}

Setup first: git fetch -q origin && git checkout -B fix/${it.key} origin/${it.branch}
A reviewer reported:
---
${review}
---
Fix every real finding (skip ones you verify are wrong, say why). Then merge the latest origin/arch/next (git merge origin/arch/next; CHANGELOG conflicts keep both entries; catalog .tsv conflicts take both lines and run \`cargo run -p openecraft-i18n --example tidy\`). Run the checks for before pushing. Commit, then:
  git push origin HEAD:${it.branch}
  gh pr create --repo Wildness7471/OpenECraft --base arch/next --head ${it.branch} --title "<imperative title>" --body "<what changed and why in plain words; roadmap item ${it.item} and its done-when; tests run and results; what is not done>\n\n🤖 Generated with [Claude Code](https://claude.com/claude-code)"
Return: PR URL, final gate results, findings fixed and skipped, what is not done.`

const REVIEW_FIX = (it, built) => `${COMMON(it, 'Opus')}

Setup first: git fetch -q origin && git checkout -B fix/${it.key} origin/${it.branch}
You review and finish a small change (size S) built by another agent. Its report:
---
${built}
---
Read \`git diff origin/arch/next...HEAD\` and AGENTS.md. Check: real bugs and edge cases, data loss, old project files still loading, whether the done-when is truly met (${it.spec}), AGENTS.md rules, needless complexity. Fix every real problem you find. Then merge the latest origin/arch/next, run the checks for before pushing, commit, push (git push origin HEAD:${it.branch}) and open the pull request as in the fix step:
  gh pr create --repo Wildness7471/OpenECraft --base arch/next --head ${it.branch} --title "<imperative title>" --body "<what changed and why in plain words; roadmap item ${it.item} and its done-when; review findings and fixes; tests run and results; what is not done>\n\n🤖 Generated with [Claude Code](https://claude.com/claude-code)"
Return: PR URL, findings and fixes, final check results, what is not done.`

return await pipeline(
  ITEMS,
  (it) => agent(BUILD(it), { label: `build:${it.key}`, phase: 'Build', model: 'sonnet', isolation: 'worktree' }),
  (built, it) => small(it)
    ? agent(REVIEW_FIX(it, built), { label: `review-fix:${it.key}`, phase: 'Review', model: 'opus', isolation: 'worktree' }).then(f => ({ done: true, review: f, fix: f }))
    : agent(REVIEW(it, built), { label: `review:${it.key}`, phase: 'Review', model: 'opus' }).then(r => ({ built, review: r })),
  (prev, it) => prev.done
    ? { item: it.item, review: prev.review, fix: prev.fix }
    : agent(FIX(it, prev.review), { label: `fix:${it.key}`, phase: 'Fix', model: 'sonnet', isolation: 'worktree' }).then(f => ({ item: it.item, review: prev.review, fix: f })),
)