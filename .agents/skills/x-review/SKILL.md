---
name: x-review
description: Compose $x-review-audit -> $x-review-record over one scope. Audit a Git scope read-only by category (security last), then persist the findings into the registry as one registry-only local commit. Use only when the user explicitly invokes $x-review; empty scope reviews the uncommitted changes (`git diff HEAD`), `N` reviews `git diff HEAD~N`, a commit sha reviews `git diff <sha>`, and `all` selects the whole repository.
---

# Review (audit, then record)

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-review.md` from the Git root if present.
Use the skill-specific rules for repository details. Apply them within the
selected scope and the user's authorization. Continue with the available rules
when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

`$x-review` is syntactic sugar composing two child skills **strictly in order**
under one baseline:

`review-audit` → `review-record`

Child skills own their protocols, safety checks, and repository rules;
`$x-review` owns only the sequence. Never push, amend, or rewrite history, and
leave versions and tags unchanged.

## Input

At most one optional argument, using the
[scope table in `$x-review-audit`](../x-review-audit/SKILL.md#select-the-scope)
(empty → uncommitted changes, `git diff HEAD`; `N` → `git diff HEAD~N`; a commit
sha → `git diff <sha>`; `all` → the whole repository). Reject invalid scopes per `$x-review-audit`; never
guess.

## Composed pipeline

1. **Audit ([`$x-review-audit`](../x-review-audit/SKILL.md)):** Review the
   whole scope read-only, vertically by category with security last, and
   produce the structured findings report with registry verdicts.
2. **Record ([`$x-review-record`](../x-review-record/SKILL.md)):** Once the
   audit has completed the entire scope, persist its report as one
   registry-only local commit. Make no commit when there is nothing to record
   or no registry is designated.

`$x-overhaul` does not use this composition: it audits first, fixes, and then
records only what remains unresolved.

## Report

The audit report (scope, category coverage, findings, registry verdicts,
checks, limits) followed by the record outcome (entries added, revised, or
removed, and the commit hash and subject, or why none was created).
