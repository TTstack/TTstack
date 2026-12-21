---
name: x-review-audit
description: Inspect a selected Git scope vertically by review objective category (security last) and report evidence-backed findings in a fixed structured format, strictly read-only (persist them with $x-review-record, or use $x-review to do both). Use only when the user explicitly invokes $x-review-audit.
---

# Audit a change (read-only)

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-review-audit.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

**Strictly read-only.** Keep the checkout, index, refs and every tracked file
(including the findings registry) unchanged, and never stage or commit. If
verification needs to generate files, use a disposable snapshot. Persisting
findings is the job of `$x-review-record`; this skill only produces the report that
`$x-fix` and `$x-review-record` consume.

## Read the registry, never write it

Read the findings registry (`docs/audit.md` unless the project instructions
name another) to recheck the existing entries that the scope and current
category cover, and report a verdict for each: still holds, revise (basis
changed), or remove/move per repository policy (defect no longer reproduces),
always with evidence. When the repository has no registry, report the findings
only. Standalone runs end with the report; run `$x-review-record` afterwards to
persist it.

## Select the scope

Accept at most one optional argument: a non-negative integer `N` (default `0`),
a commit sha, or `all`. Reject options, branch or tag names, ranges, and counts
or shas outside the available history. Record the starting HEAD and Git status.

When the requested scope cannot be honored exactly, stop before any review work.
Do not substitute a different scope, clamp a count, widen to the whole history,
or pick a nearby revision. Report the rejection with the evidence (`git rev-parse
--verify --end-of-options`, `git rev-list --first-parent --count HEAD`), the
available valid scopes, and that no findings were produced. A completed review
always covers the scope that was asked for, never a stand-in for it.

| Argument | Reviewed content |
|---|---|
| omitted (`N = 0`) | `git diff HEAD`: every uncommitted tracked change (staged and unstaged) plus the intended untracked files from `git ls-files --others --exclude-standard`, against `HEAD`. |
| positive integer `N` | `git diff HEAD~N`: the last `N` first-parent commits together with any uncommitted changes and intended untracked files, reviewed as one change. |
| commit sha | `git diff <sha>`: everything after that commit (the commit itself excluded) together with any uncommitted changes and intended untracked files. |
| `all` | Inventory tracked paths and inspect their current working-tree contents, accounting for pending deletions. |

Resolve `HEAD~N` as a commit with `git rev-parse --verify --end-of-options`
and a quoted commit expression. `git rev-list --first-parent --count HEAD`
gives the available history `C`; `N` is valid when `0 ≤ N ≤ C`. When `N`
equals `C`, `HEAD~N` does not exist: compare against the empty tree only if the
oldest commit is genuinely parentless. A truncated clone makes that commit a
shallow boundary that still records a parent, so stop and report instead of
widening the diff to every file. When `N` exceeds `C`, the requested scope does
not exist and the review stops per the rule above. When the default selection
has no changes at all, report that nothing is selected and stop; never fall
back to the latest commit. For `N > 0`, distinguish a still-present regression
from one already repaired in the working tree.

A sha is a hex token of 4–40 characters that
`git rev-parse --verify --end-of-options "<sha>^{commit}"` resolves to a
commit whose full id starts with the token (so branch and tag names are
rejected) and that is an ancestor of `HEAD` (`git merge-base --is-ancestor`).
An all-digit token shorter than 7 characters is a count; with 7 or more it is a
sha. To include the commit itself, pass its parent sha or the matching `N`.

## Vertical review categories (security last)

Audit the selected snapshot **vertically, one fine-grained objective category
at a time**, in strict order. Complete each category—including refuting
candidates against guards, caller obligations, and tests, and logging the
confirmed findings and registry verdicts in the running report and ledger—before
advancing to the next category. **At most one
category `C` may be active at any time:** never pre-scan future categories,
never launch `run_workflow` scripts or parallel multi-category subagent
matrices (`1..9` or `2..9`), and **never begin inspecting Security categories
`7`–`9` until categories `1`–`6` have each completed and logged their
findings and verdicts in the report**. Prefer direct in-session inspection of category
`C` (delegating at most 1–2 bounded read-only file-slice helpers scoped
exclusively to active category `C` when `all` genuinely requires it). If a
narrow scope has no surface in a category, verify that briefly and advance
without reordering. Always keep security-related categories (`7`–`9`) after all
non-security categories (`1`–`6`), with more directly adversarial topics last:

1. **Documentation, Contracts & Metadata Alignment** — guides, API docs/rustdoc,
   specs, examples, and skill/UI metadata vs actual code and contracts.
2. **API Semantics, Core Domain Logic & Boundary Conditions** — public exports,
   defaults, domain invariants, state transitions, edge/range bounds
   (empty/single-entry, `[start, end)`, split/merge edges), and reachable
   incomplete placeholders (`todo!`, `unimplemented!`, stubs).
3. **Persistence, Format Compatibility & Crash Recovery** — multi-step durable
   transitions, sync/publication order,
   interrupted-write/torn-tail/staged-root recovery, reopen consistency, and
   persisted/wire/schema compatibility.
4. **Error Handling, Failure Propagation & Resource Lifecycle** — typed error
   classification/chains, fail-stop latches, post-commit error rules,
   partial-failure rollback/cleanup, bounded memory and queues/buffers,
   FD/handle/temp-file/orphan cleanup, and teardown.
5. **Concurrency, Synchronization & Ordering** — lock order, deadlock/convoy
   avoidance, lock scope across I/O or heavy work, waiter/wakeup barriers,
   resource/namespace exclusion, atomics, and snapshot isolation.
6. **Performance, Test Fidelity & Build/CI Gates** — quantified hot/warm-path
   regressions, regression test coverage/fidelity, parallel-test and scratch
   isolation, lint suppressions (such as `#[allow(...)]`), feature flags, and
   CI/build parity.
7. **Security I — Memory & Aliasing Safety (`unsafe` Soundness)** — `unsafe`
   blocks, raw pointers, arenas/slabs, FFI/syscalls, `Send`/`Sync`,
   Stacked/Tree Borrows provenance, aliasing exclusion, and `// SAFETY:`
   preconditions (or fast-verify `#![deny(unsafe_code)]`/`#![forbid(unsafe_code)]`
   and language memory-safety guarantees when none exist in scope).
8. **Security II — Data Storage, Decoding & Untrusted-Record Safety** —
   malformed/truncated persisted or wire records, integer/length/offset
   overflow and narrowing before allocation/slicing,
   checksum/CRC/header/tag/codec validation, bounded decoding without
   amplification, and cryptographic/Merkle proof soundness.
9. **Security III — Isolation, Privilege & Adversarial Boundary Security (last)**
   — path traversal, symlink/FIFO/device substitution, lock/permission
   boundaries, secret/env hygiene, and (when present) command, argument, or
   prompt injection and sandbox/transport isolation.

## Review and report

Within each category, read the owning contracts, implementations, callers, and
tests in the selected snapshot and test every candidate against existing guards
and caller obligations. For a full review, track coverage by category and
tracked file and identify any gaps.

Group confirmed findings by category and root cause, ordered by impact, using
one fixed record per finding so `$x-fix` and `$x-review-record` read it identically:

- `id`: the existing audit ID, or `new-<n>`;
- `category`: `1`–`9` and `severity`: `CRITICAL` → `LOW`;
- `location`: `file:line`;
- `trigger`, `outcome` (observed or traced), and `evidence` that distinguishes
  it from correct behavior;
- `fix_direction`: the minimal repair;
- `disposition`: `Open`, `Won't Fix` (with the affected target and reason), or
  `Rejected` (with the refutation) per repository policy.

Add the registry verdicts (above), the scope, category coverage, checks
performed, and remaining limits, including when no confirmed findings remain.
