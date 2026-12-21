---
name: x-commit
description: Validate intended worktree changes and create atomic local commits incrementally, one coherent root-cause unit at a time. Use only when the user explicitly invokes $x-commit.
---

# Commit intended changes

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-commit.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

Validate and commit the selected changes locally **one coherent root-cause unit
at a time** as each unit passes checks. `$x-commit` owns any repository version/tag finalization step (executed once
at standalone finalization, or as Phase 4 of a composing `$x-overhaul`).

Registry path: `docs/audit.md` unless the project instructions name another.

## Input

Optional Git pathspecs from the user prompt. Given pathspecs → only matching
changes are candidates and everything else is baseline. Empty → all intended
changes. Reject option-like input and unknown flags; place pathspecs after `--`
when running Git commands. An unmatched pathspec selects nothing. A summary
supplied in ordinary prompt text describes the intended commit. Keep explicit
path restrictions even when the user also supplies a summary.

## Preflight

Run `git status --short --branch` and record the staged, unstaged, and
untracked baseline plus the starting `HEAD` and the current version. Identify
owned paths and hunks; preserve staged boundaries and unrelated work. If
nothing is intended, report that and stop.

## Protocol

Partition the intended diff into coherent units by root cause or behavior (each
with its tests and documentation), then process **strictly one unit end-to-end
at a time**—do not accumulate extra edits across units or defer committing
validated clean units until the end:

1. **Freeze unit paths/hunks.** Identify the exact paths and hunks belonging to
   this single unit before touching anything.
2. **Review the unit.** Read full implementations, callers, and the owning
   contracts. Check invariants, boundary and failure paths, concurrency and
   global state, feature isolation, and public or persisted compatibility.
   Refute candidates against the evidence before acting; merge same-root
   findings.
3. **Hold defective units.** If the unit contains a confirmed defect, report it
   with exact locations, leave that unit uncommitted for repair, record an
   actionable finding in `docs/audit.md` where applicable, and move immediately
   to the next independent unit.
4. **Validate the unit.** Run the repository's formatting, lint, build, and test
   gates for the unit's affected surface. Validate in a disposable worktree
   when other dirty baseline could affect the result. Format only owned files.
5. **Commit immediately.** Stage exact paths or hunks for this unit, inspect
   `git diff --cached` (including `--check`), and commit immediately with the
   repository's configured identity and message style. One root cause per
   commit. Preserve unrelated staged hunks: use an isolated index or worktree
   if other changes are already staged. When overlap cannot be separated
   safely, leave it untouched, report it, and continue with independent units.
6. **Finalize.** After the last unit commits, review the aggregate
   `starting_HEAD..HEAD` diff once and reuse unchanged-state results. When
   running standalone, complete any owed version/tag step defined by repository
   rules once after required checks pass (otherwise leave versions and tags
   unchanged). When composed inside `$x-overhaul`, run as Phase 4: commit any
   remaining owned `staged`/`worktree` units, execute the final gate on the
   aggregate state, and run any owed version/tag step once.

## Report

Scope, units held for repair, validation run, compatibility impact, commit
hashes and subjects in order, version/tag outcome (or confirmation that
versions and tags were left unchanged), and the baseline left untouched.
