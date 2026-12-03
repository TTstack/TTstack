---
name: x-review
description: Inspect a selected Git scope and report evidence-backed defects. Use only when the user explicitly invokes $x-review.
---

# Review a change

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-review.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Return findings in the response. Keep the checkout, index, refs and audit registry
read-only. If verification needs to generate files, use a disposable snapshot.

## Select the scope

Accept at most one scope argument. Reject options, invalid revisions and counts
outside the available first-parent history. Record the starting HEAD and Git status.

| Scope | Snapshot and comparison |
|---|---|
| Omitted or one revision | Compare the commit with its first parent, using the empty tree for a root commit. |
| Positive integer N | Select the last N commits on the first-parent chain. Compare HEAD with the first parent of the oldest selected commit, or the empty tree if that commit is the root. |
| A..B | Inspect the endpoint diff and use the range log for context. |
| staged | Inspect the index diff. Read full files and verify callers and tests from the index snapshot. |
| worktree | Inspect the diff against HEAD and the intended untracked files. |
| all | Inventory tracked paths and inspect their current working-tree contents, accounting for pending deletions. |

Resolve revisions as commits with `git rev-parse --verify --end-of-options`
and a quoted commit expression. Use the repository's scope conventions for
ambiguous numeric names. For a count, `git rev-list --first-parent --count HEAD`
gives the available history. Use `HEAD~N` only when that count exceeds N.
For a historical selection, distinguish a still-present regression from one
already repaired at HEAD.

## Review and report

Read the owning contracts, implementations, callers and tests in the selected
snapshot. Check reachable boundary and failure paths, concurrency and public
or persisted compatibility where relevant. Test each candidate against existing
guards and caller obligations. For a full review, track coverage and identify
any gaps.

Group findings by root cause and order them by impact. Give the location, the
trigger, the observed or traced outcome, and the evidence that distinguishes
it from correct behavior. Reference existing audit IDs when applicable.
Report the scope, checks performed and remaining limits, including when no
confirmed findings remain.
