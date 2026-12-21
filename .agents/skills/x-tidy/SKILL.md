---
name: x-tidy
description: Conservatively reconcile verified documentation and provably safe code duplicates, committing each validated topic or cluster locally with logical correctness first. Use only when the user explicitly invokes $x-tidy.
---

# Conservative tidy

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-tidy.md` from the Git root if present.
Use the skill-specific rules for repository details such as ownership maps,
checks, or formatting. Apply them within the selected scope and the user's
authorization. Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

**Logical correctness is the first principle.** Execute conservatively: only
perform safe, directly verifiable cleanups. Whenever behavioral equivalence,
ownership, contract intent, or caller impact is not completely certain, **do
not** take risks abstracting, merging, deleting, or rewriting—leave it
untouched and report it.

Process **one coherent owning topic (documentation) or duplication cluster
(code) vertically end-to-end and create one atomic local commit per validated
unit immediately**—never pile up unrelated edits in the working tree to split
at the end. Leave versions and tags unchanged; `$x-bump-version` owns version
and tag bumps. Never push, amend, or rewrite history unless explicitly
requested (a composing `$x-overhaul` tracks these commits under its ledger).

## Input

Optional mode (`docs` or `code`) and/or paths or a named target (a crate,
module, package, or symbol). Empty → both safe documentation reconciliation and
provably safe code deduplication across the repository. Reject unknown options;
never guess.

## Preflight

Run `git status --short --branch` and record the starting `HEAD` and baseline;
preserve unrelated edits throughout. Identify each documentation topic's owner
before editing docs. For code edits, build and run the tests and linters for
the affected surface **before** any edit and record the baseline result.

## Protocol

### Documentation (safe reconciliation)

1. **Inventory.** Start at the documentation index or map. List each page, its
   owning topic, and its intended readers. Mark clearly stale, duplicated,
   orphaned, and unreferenced items.
2. **Verify claims against source.** Check every disputed statement against
   implementation, tests, manifests, build files, recorded measurements, and
   contracts. Preserve the measured revision, configuration, units, and limits
   of historical results; do not restate old results as current guarantees.
   When implementation contradicts an intended guarantee, report the
   discrepancy for `$x-review` instead of silently rewriting the guarantee.
3. **Consolidate at the owner (one topic at a time).** Keep each explanation
   with its single owning page and replace clear duplicates with links. Remove
   obsolete material only after checking every caller: Markdown links and
   anchors, doc includes, manifest and build paths, scripts, and skill prompts.
   Preserve runnable examples, fixtures, reproduction steps, and exact
   identifiers. Update navigation, incoming paths, and anchors in the same
   change.
4. **Validate and commit immediately.** Run `git diff --check`, resolve every
   changed relative link and `#anchor`, check affected examples against their
   source or a real command, and validate changed YAML front matter and skill
   metadata. Stage only this topic's exact owned paths, inspect
   `git diff --cached` (including `--check`), and commit locally before moving
   to the next topic.

### Code (provably safe deduplication)

1. **Discover candidates (read-only).** Look for clearly identical or
   near-duplicate logic: copied functions, parallel match/if chains, repeated
   literal tables, format strings and magic numbers, duplicated config parsing,
   or copy-pasted tests. Rank by clear maintenance value. If copies already
   drifted in behavior, flag them as a review finding instead of merging them.
2. **Conservative gate (one cluster at a time).** Before editing a cluster:
   - **Locate an existing owner:** Prefer an existing module, crate, package,
     or utility seam that already owns that responsibility. Do not invent a
     `common`/`utils` dump or a speculative abstraction whose only callers are
     the copies you remove.
   - **Prove every difference:** Classify differences as provably accidental
     (safe to converge) or intentional/uncertain. If equivalence is not
     completely certain—including error messages, ordering, panics, feature
     gates, lock/drop order, or edge cases—leave the copies separate and report
     them.
3. **Extract, verify, and commit immediately.** Freeze the cluster's owned
   paths, move only the proven-equivalent logic to the existing owner, keep
   public names, signatures, and persisted/wire formats unchanged, update every
   call site and related doc in the same change, and remove now-dead code. Run
   formatting, linters, and focused tests (with isolated scratch directory
   where required by repository rules) and compare against the recorded
   baseline. Stage only the cluster's exact owned paths, inspect
   `git diff --cached` (including `--check`), and commit locally before
   starting the next cluster.

## Stop conditions

Stop and leave an item untouched whenever:

- a doc's owner is ambiguous, a claim cannot be verified against live code, or
  moving content would weaken a contract or historical record;
- behavioral equivalence of duplicated code is not completely certain;
- merging would require speculative abstraction, mode flags, a new
  `common`/`utils` layer, or any public/persisted/wire-format change;
- edits would overlap unowned dirty baseline.

Report skipped items, reasons, and any suspected defects for `$x-review` rather
than guessing.

## Report

Each committed topic or cluster (commit hashes and subjects in order), what
moved, consolidated, or changed, net line and duplication delta (for code),
skipped uncertain items and reasons, claims or drifted copies routed to
`$x-review`, validation run vs baseline, confirmation that versions and tags
were left unchanged, and the untouched baseline.
