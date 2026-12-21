---
name: x-fix
description: Globally serialize selected findings and owned units (no parallel fixes; security/adversarial issues strictly last), committing each validated issue independently with one atomic local commit. Use only when the user explicitly invokes $x-fix.
---

# Repair selected findings

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-fix.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

Execute **globally serially** across the selected findings and units—**never**
fix in parallel, never run `run_workflow` scripts or parallel subagents/worktrees
to repair or commit multiple issues concurrently, and keep at most **one** issue
active at any moment. Order work vertically by review category (non-security
issues first; **all security and offensive/defensive issues strictly last** in
ascending adversarial order), rechecking, repairing, validating, and committing
**one independent issue per conforming atomic local commit** so edits never
pile up in the working tree. Leave versions and tags unchanged;
`$x-bump-version` owns version and tag bumps.

Registry path: `docs/audit.md` unless the project instructions name another.

## Input

With an explicit review finding, use the report as input and match any existing
registry entry. With uncommitted owned `staged`/`worktree` changes (supplied
directly or handed off by `$x-overhaul`), treat each coherent validated unit
as an atomic commit target after repairing any confirmed defects inside it.
Otherwise select the open audit entries, optionally narrowed by finding ID or
path. An absent registry leaves explicitly supplied findings actionable. Reject
option-like input and unknown flags; place Git pathspecs after `--`, treat an
unmatched pathspec as selecting nothing, and keep explicit path restrictions
even when a summary is supplied in ordinary prompt text.

## Preflight

Run `git status --short --branch` and record the staged, unstaged, and
untracked baseline plus the starting `HEAD`. Freeze each unit's paths before
editing and preserve unrelated changes. Follow any existing registry rules.
With an empty selection, report it and stop without changing versions or tags.

## Protocol

Order the selected findings by the
[vertical review categories in `$x-review-audit`](../x-review-audit/SKILL.md#vertical-review-categories-security-last)
(non-security categories `1`–`6` first, security-related categories `7`–`9`
last in ascending adversarial order), and `CRITICAL -> LOW` within each
category. Treat any issue tied to memory/aliasing safety, untrusted-input or
overflow/proof safety, or isolation, privilege, injection, or other
offensive/defensive attack surfaces as security-related even if originally
filed under another category, and **do not start any security-related issue
until every non-security issue has finished and committed on a clean tree**.

Process **strictly one independent issue completely end-to-end before touching
the next** (global serial execution—zero parallelism across issues, never
batch-edit multiple issues into a dirty worktree to classify later):

1. **Triage on current `HEAD`.** Read the current implementation, its callers,
   tests, and applicable contracts for this finding; merge any other selected
   entries that share the exact same root cause. If current code disproves or
   already fixes the entry, record the evidence and apply the repository's
   registry disposition immediately (committing a standalone registry-only
   documentation commit when no code change accompanies it) before moving on.
2. **Verify the trigger.** For a behavior fix, run a focused regression against
   the unfixed code first. For a documentation finding, check the claim, link,
   or example against its source. If a race or crash window cannot be
   reproduced deterministically, say `"traced, not reproduced"` in the commit
   message instead of claiming a reproduction.
3. **Fix the root cause.** Keep the fix minimal and sweep sibling callers of
   the same root cause. Check error chains, cleanup paths, concurrency and
   global state, feature gates, and compatibility (public API, persisted or
   wire format). Never silently accept a breaking change: leave the entry
   `Open` and report it for the user's decision.
4. **Immediate atomic commit (one independent issue → one conforming commit).**
   The unit is the code fix (or owned validated change), its regression test,
   the affected documentation, and the disposition of any matching registry
   entry. Never combine unrelated issues into one commit. If a confirmed defect
   inside an owned uncommitted unit cannot be fixed safely now (such as an
   unapproved break or failed validation), leave that unit uncommitted, record
   the actionable finding in `docs/audit.md` where applicable, and continue
   with independent units. Verify with the focused regression and applicable
   checks (using a disposable worktree when unrelated dirty baseline could
   affect the result) before staging the exact paths or hunks, inspecting
   `git diff --cached` (including `--check`), and committing immediately with
   the repository's configured identity and commit-message conventions.
   Preserve unrelated staged hunks (using an isolated index or worktree if
   needed; leave inseparable overlap untouched and report it). Format only
   owned files, and return the owned working tree to clean before starting the
   next issue or unit.
5. **Dispositions.** `Won't Fix` requires a confirmed real defect plus a
   concrete reason the safe fix is disproportionate (or another repository
   policy ground such as unsupported targets); commit standalone registry-only
   dispositions (`Won't Fix`, `Rejected`, or pruning per repository policy)
   immediately so dirty edits never carry over. Never commit an unfixed `Open`
   inventory ahead of actionable defects, and never clear the registry merely
   to empty `Open`. Missing evidence, failed validation, or ownership overlap
   is a blocker that leaves the entry `Open`, not a disposition. Continue with
   independent safe units.
6. **Self-review.** When running standalone, after all selected categories
   finish, re-review `starting_HEAD..HEAD` and any uncommitted in-scope paths
   with the same evidence standard. A newly confirmed in-scope defect enters
   this loop in its category and gets its own immediate atomic commit. Track
   outstanding findings in the existing registry or, if none exists, in the
   report. (When composed inside `$x-overhaul`, process the handed-off
   findings and any owned uncommitted `staged`/`worktree` units in vertical
   category order — security last — atomically committing each validated root
   cause or coherent unit immediately, and leave the final gate and
   version/tag check to `$x-bump-version` / `$x-overhaul`.)
7. **Final gate.** When running standalone, run the repository checks for the
   affected surface once on the final state. Reuse checks that already passed
   on identical state. Leave versions and tags unchanged; `$x-bump-version` owns
   version and tag bumps. If a gate is blocked, keep the validated commits and
   report the remaining work.

## Report

Category order processed, dispositions, fixes, disproven entries removed or
rejected, `Won't Fix` justifications, validation run, compatibility impact, commit hashes
and subjects in order, confirmation that versions and tags were left
unchanged, and the baseline left untouched.
