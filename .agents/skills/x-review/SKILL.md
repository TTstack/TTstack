---
name: x-review
description: Inspect a selected Git scope vertically by review objective category (security last), incrementally record verified defects in the findings registry after each category, and report evidence-backed results. Use only when the user explicitly invokes $x-review.
---

# Review a change

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-review.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Keep the checkout, index, refs and every tracked file other than the findings
registry read-only. If verification needs to generate files, use a disposable
snapshot.

## Record the findings incrementally

The findings registry (`docs/audit.md` unless the project instructions name
another) is the deliverable, not a note appended to one. Update it
**incrementally upon completing each vertical category** rather than deferring
all writes until the end of the run:

1. Open the registry and use the entry format it already uses.
2. Append every confirmed finding for the completed category to `Open`,
   deduplicated by root cause and maintaining `CRITICAL -> LOW` severity order
   (or `Won't Fix` when repository policy specifies that disposition, such as
   unsupported architectures).
3. Recheck the existing registry entries that the scope and current category
   cover. Keep a disposition that still holds, revise one whose basis changed,
   and move or remove an entry per repository policy when its defect no longer
   reproduces.
4. Preserve unrelated entries and the file's structure.

Say in the response which entries you added, revised or removed (grouped by
category). When the repository has no registry, keep the findings in the
response and do not create one. Editing `docs/audit.md` is the only change a
standalone review makes; never stage or commit it.

When composed inside `$x-overhaul`, keep the checkout (including
`docs/audit.md`) read-only while walking all categories strictly in order
(security last), and hand the confirmed findings and rechecked registry entries
directly to `$x-fix`, so unfixed `Open` edits are never left behind before
fixes commit.

## Select the scope

Accept at most one scope argument. Reject options, invalid revisions and counts
outside the available first-parent history. Record the starting HEAD and Git status.

When the requested scope cannot be honored exactly, stop before any review work.
Do not substitute a different scope, clamp a count, widen to the whole history,
or pick a nearby revision. Report the rejection with the evidence (`git rev-parse
--verify --end-of-options`, `git rev-list --first-parent --count HEAD`), the
available valid scopes, and that no findings were produced. A completed review
always covers the scope that was asked for, never a stand-in for it.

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
gives the available history. A count N is valid when 1 ≤ N ≤ that count. When N
equals the count, compare against the empty tree only if the oldest selected
commit is genuinely parentless; a truncated clone makes that revision a shallow
boundary that still records a parent, so stop and report instead of widening the
diff to every file. When N exceeds the count, the requested scope does not exist
and the review stops per the rule above. For a historical selection, distinguish
a still-present regression from one already repaired at HEAD.

## Vertical review categories (security last)

Audit the selected snapshot **vertically, one fine-grained objective category
at a time**, in strict order. Complete each category—including refuting
candidates against guards, caller obligations, and tests, and updating
`docs/audit.md` on disk—before advancing to the next category. **At most one
category `C` may be active at any time:** never pre-scan future categories,
never launch `run_workflow` scripts or parallel multi-category subagent
matrices (`1..9` or `2..9`), and **never begin inspecting Security categories
`7`–`9` until categories `1`–`6` have each completed and persisted their
updates to `docs/audit.md`**. Prefer direct in-session inspection of category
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

Group confirmed findings by category and root cause, ordered by impact. Give
the location, the trigger, the observed or traced outcome, and the evidence
that distinguishes it from correct behavior. Reference existing audit IDs when
applicable. Report the scope, category coverage, `docs/audit.md` changes,
checks performed, and remaining limits, including when no confirmed findings
remain.
