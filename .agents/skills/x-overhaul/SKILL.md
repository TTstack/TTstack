---
name: x-overhaul
description: Compose $x-tidy -> $x-review-audit -> $x-fix -> $x-review-record -> $x-bump-version over one scope under a single ledger. Use only when the user explicitly invokes $x-overhaul; empty scope covers the uncommitted changes (`git diff HEAD`), `N` covers `git diff HEAD~N`, a commit sha covers `git diff <sha>`, and `all` selects the whole repository.
---

# Scoped overhaul

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-overhaul.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

`$x-overhaul` is syntactic sugar composing five child skills **strictly in
order** under one baseline and ledger:

`tidy` → `review-audit` → `fix` → `review-record` → `bump-version`

Child skills own their operational protocols, atomic commits, safety checks,
and repository rules; `$x-overhaul` owns only the phase sequence, the shared
ledger, and the final aggregate gate before Phase 5. Local commits only.
Creating a branch, pushing, opening a PR, publishing, deploying, amending, or
rewriting history requires the user's explicit request.

## Input

At most one optional argument, using the
[scope table in `$x-review-audit`](../x-review-audit/SKILL.md#select-the-scope)
(empty → uncommitted changes, `git diff HEAD`; `N` → `git diff HEAD~N`; a commit
sha → `git diff <sha>`; `all` → the whole repository). Reject invalid scopes per `$x-review-audit`; never
guess.

## Preflight and ledger

1. Record `git status --short --branch`, branch, starting `HEAD`, and the
   staged, unstaged, and untracked baseline. Stop on an in-progress merge,
   rebase, or cherry-pick, or on a detached `HEAD` the user did not choose.
2. Freeze the scope, owned paths, and intersecting `Open` / `Won't Fix` entries.
   Keep one ledger covering scope, phases, categories, units, findings,
   validation, versions, and tags (outside the worktree if the run may outlast
   one context window; include a tracked-file coverage ledger with gaps for
   `all`).

## Composed pipeline

Execute the five stages **strictly in order** without reordering or
interleaving:

1. **Tidy ([`$x-tidy`](../x-tidy/SKILL.md)):** Conservatively reconcile
   in-scope verified docs and provably safe code duplicates (skipping anything
   uncertain; committing each validated unit locally). Route discrepancies and
   drifted copies to Phase 2.
2. **Review audit ([`$x-review-audit`](../x-review-audit/SKILL.md)):** Run read-only over the
   frozen scope, walking the
   [vertical review categories](../x-review-audit/SKILL.md#vertical-review-categories-security-last)
   strictly in order (`1`–`6` first, security `7`–`9` last). Keep the
   structured findings report and registry verdicts in the ledger and hand
   them to Phase 3.
3. **Fix ([`$x-fix`](../x-fix/SKILL.md)):** Resolve the handed-off findings and
   intersecting registry entries in vertical category order (security last),
   **atomically committing** each validated root cause (and any owned
   uncommitted unit that passed review and repair) one by one as work
   progresses. Record outcomes and blockers in the ledger.
4. **Review record ([`$x-review-record`](../x-review-record/SKILL.md)):** Persist only what is still
   unresolved after Phase 3—blocked findings, items awaiting a user decision,
   dispositions, and registry verdicts not already applied by fix commits—as
   one registry-only local commit. Skip when there is nothing to record.
5. **Bump version ([`$x-bump-version`](../x-bump-version/SKILL.md)):** Run the
   repository's final gate once on the stable aggregate state (`all` runs the
   full gate even with no fixes; reuse identical-state passes), then invoke
   [`$x-bump-version`](../x-bump-version/SKILL.md) once when the gate passed
   and no in-scope `Open` entry or coverage gap remains (never an empty commit;
   if blocked, keep validated commits and report the owed step).

## Report

Scope and starting `HEAD`, phase-by-phase and category coverage with gaps,
commit hashes and subjects in order, findings fixed / pruned / rejected / won't
fix / still open with blockers, decisions needed, validation run and isolation,
compatibility impact, version/tag outcome, and the baseline left untouched.
