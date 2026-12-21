---
name: x-overhaul
description: Compose $x-commit, $x-tidy-docs, $x-review, and $x-fix vertically by category (security last) over one scope under a single ledger, plus final gate. Use only when the user explicitly invokes $x-overhaul; empty scope selects the latest commit and all selects the whole repository.
---

# Scoped overhaul

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-overhaul.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

`$x-overhaul` is a thin composition of
[`$x-commit`](../x-commit/SKILL.md),
[`$x-tidy-docs`](../x-tidy-docs/SKILL.md),
[`$x-review`](../x-review/SKILL.md), and
[`$x-fix`](../x-fix/SKILL.md) under one baseline and ledger. Child skills own
their operational protocols, safety checks, and repository rules; `$x-overhaul`
owns only sequencing, the shared ledger, and the final cross-category gate
(delegating any owed version/tag finalization to `$x-commit`). Never
accumulate multi-issue or multi-category edits in the working tree.

Local commits only. Creating a branch, pushing, opening a PR, publishing,
deploying, amending, or rewriting history requires the user's explicit request.

## Input

At most one scope token, using the
[scope table in `$x-review`](../x-review/SKILL.md#select-the-scope)
(empty → latest commit; only `all` selects the whole repository). Reject
invalid scopes per `$x-review`; never guess.

## Preflight and ledger

1. Record `git status --short --branch`, branch, starting `HEAD`, and the
   staged, unstaged, and untracked baseline. Stop on an in-progress merge,
   rebase, or cherry-pick, or on a detached `HEAD` the user did not choose.
2. Freeze the scope, owned paths, and intersecting `Open` / `Won't Fix` entries.
   Keep one ledger covering scope, categories, units, findings, validation,
   versions, and tags (outside the worktree if the run may outlast one context
   window; include a tracked-file coverage ledger with gaps for `all`).

## Composed pipeline

1. **Settle owned `staged`/`worktree` units (`$x-commit`):** When the scope is
   `staged` or `worktree`, invoke [`$x-commit`](../x-commit/SKILL.md) in
   composed mode on the frozen paths/hunks (deferring any version/tag step to
   Step 3, routing fixable blockers through [`$x-fix`](../x-fix/SKILL.md), and
   leaving only unapproved breaks or inseparable baseline overlaps `Open`). The
   category loop below then covers `starting_HEAD..HEAD` plus any still-held
   owned paths.
2. **Walk categories `1..9` strictly in order (security last):** Follow the
   [vertical review categories and single-category rule in `$x-review`](../x-review/SKILL.md#vertical-review-categories-security-last).
   Skip empty categories briefly in the ledger without reordering, keep edits
   and commits strictly sequential, and return the owned working tree to clean
   before advancing to `C + 1`:
   - **Category `1`:** Invoke [`$x-tidy-docs`](../x-tidy-docs/SKILL.md) on the
     frozen scope (`all`: all tracked docs and metadata; diff: affected docs),
     routing code-vs-contract contradictions to their matching category
     (`2`–`9`).
   - **Categories `2`–`9`:** Invoke [`$x-review`](../x-review/SKILL.md) in
     composed mode for active category `C` on current `HEAD` → invoke
     [`$x-fix`](../x-fix/SKILL.md) on `C`'s confirmed findings and
     intersecting registry entries (one immediate atomic commit per root cause,
     then `C`'s standalone registry dispositions).
   - Update the ledger with `C`'s reviewed paths, commits, validation, and
     remaining blockers before advancing.
3. **Final gate and release:** After Category `9`, re-review
   `starting_HEAD..HEAD` across commits and callers with `$x-review`. Run the
   repository's formatting, lint, build, and test gates once on the stable
   state (`all` runs the full gate even with no fixes; reuse identical-state
   passes). Then invoke [`$x-commit`](../x-commit/SKILL.md)'s version/tag
   finalization step once when the gate passed and no in-scope `Open` entry or
   coverage gap remains. Never make an empty commit; if blocked, keep validated
   commits and report the owed step.

## Report

Scope and starting `HEAD`, category-by-category coverage and gaps, commit
hashes and subjects in order, findings fixed / pruned / rejected / won't fix /
still open with blockers, decisions needed, validation run and isolation,
compatibility impact, version outcome, and the baseline left untouched.
