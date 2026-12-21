---
name: x-bump-version
description: Check whether a repository version bump (and optional local annotated tag) is owed, and perform at most one local bump commit. Use only when the user explicitly invokes $x-bump-version.
---

# Bump version

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-bump-version.md` from the Git root if present.
Use the skill-specific rules for repository details such as release files,
eligibility whitelists, checks, or tagging rules. Apply them within the
selected scope and the user's authorization. Continue with the available rules
when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

Version-only workflow. It checks whether a version bump (and optional local
annotated tag) is owed and creates **at most one** `chore: bump version to
X.Y.Z` local commit (never mixing feature or fix edits into it). Never push,
open a PR, publish, amend, or rewrite history unless explicitly requested.

## Input

Optional scope (`all`, a positive integer `N`, or a commit sha, as in
`$x-review-audit`) or
explicit release target from the user prompt. Empty → follow the repository's
default eligibility check since the latest version commit. Reject unknown
options and unresolvable targets; never guess.

## Preflight

Run `git status --short --branch` and record the branch, starting `HEAD`,
current manifest version(s), latest version commit, and any uncommitted edits
in release files (manifest, lockfile, changelog). Never sweep unowned
release-file edits.

## Protocol

1. **Check eligibility.** Apply the repository's release policy from
   `.agents/skill-rules/x-bump-version.md`, `.agents/skill-rules/common.md`, or
   its referenced release protocol:
   - If the repository defines **no automatic version-bump policy** and the
     user did not request a specific increment, report that no bump is owed and
     stop with versions and tags unchanged.
   - Check the repository's path whitelist or trigger rule against the latest
     version commit (and check whether a committed release is missing a
     required local tag).
   - Never fold an unapproved breaking public API or persisted-format change
     into a patch bump; stop and report it for the user's decision.
   - Require passing gates and zero in-scope blocking `Open` findings or
     coverage gaps when repository policy requires them.
2. **Apply bump once.** If a bump is owed:
   - Verify starting/current versions match repository invariants (e.g.,
     lockstep versions) and confirm the intended tag name has no conflict when
     tagging applies.
   - Update only the repository's designated release files (manifest, tracked
     lockfile if applicable, changelog draft if required by policy). Never
     force-add an ignored lockfile.
   - Run manifest/metadata verification and any required gate not already
     passing on identical state.
   - Stage only those exact release files, inspect `git diff --cached`
     (including `--check`), and commit `chore: bump version to X.Y.Z` locally.
     Never make an empty commit.
3. **Local tag (only when repository policy requires it).** Create the
   annotated local tag pointing to the bump commit (or resume a missing tag on
   an already verified release commit) and verify `git cat-file -t` and
   `git rev-parse "refs/tags/${tag}^{commit}"`. Leave tags local.

## Report

Starting and final versions, eligibility evidence (base commit and matched
paths, or why skipped), gate/metadata checks run, bump commit hash and subject
(if created), verified tag name and target commit (if created or resumed), any
blocker, and the baseline left untouched.
