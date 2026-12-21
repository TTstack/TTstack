---
name: x-tidy
description: Conservatively discover verified documentation and provably safe code-cleanup items and hand them off to $x-fix with explicit safety principles (no changes to $x-fix). Use only when the user explicitly invokes $x-tidy.
---

# Conservative tidy

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-tidy.md` from the Git root if present.
Use the skill-specific rules for repository details such as ownership maps,
checks, or formatting. Apply them within the selected scope and the user's
authorization. Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

**Logical correctness is the first principle.** `$x-tidy` is a thin
conservative discovery-and-handoff wrapper over `$x-fix`:
it identifies only safe, directly verifiable cleanups and passes them to
`$x-fix` with explicit principles in the handoff prompt (when `$x-fix` is
absent in a checkout, execute the same atomic steps directly). Leave versions
and tags unchanged (`$x-bump-version` owns version and tag bumps). Never push,
amend, or rewrite history unless explicitly requested (a composing
`$x-overhaul` tracks the resulting commits under its ledger).

## Input

Optional mode (`docs` or `code`) and/or paths or a named target (a crate,
module, package, or symbol). Empty → both safe documentation reconciliation and
provably safe code deduplication across the repository. Reject unknown options;
never guess.

## Preflight

Run `git status --short --branch` and record the starting `HEAD` and baseline;
preserve unrelated edits throughout. Identify each documentation topic's owner
before preparing docs items. For code candidates, build and run the tests and
linters for the affected surface **before** handoff and record the baseline.

## Protocol

1. **Discover and filter conservatively (read-only).**
   - **Documentation:** Start at the index or map; verify every claim against
     implementation, tests, manifests, build files, measurements, and
     contracts. Check all callers (links/anchors, doc includes, manifests,
     build paths, scripts, skill prompts) before proposing removal. Preserve
     historical revisions/config/units/limits, runnable examples, and fixtures.
     When implementation contradicts an intended guarantee, omit it from the
     cleanup list and route it to `$x-review-audit`.
   - **Code:** Look for copied-and-patched functions, parallel match/if chains,
     repeated literal tables, format strings and magic numbers, duplicated
     config parsing, or copy-pasted tests with an **existing** owner (no new
     `common`/`utils` dump, no single-caller wrapper). Use `git log -S` for
     copies that diverged over time and rank candidates by cost (duplicated
     lines, copy count, churn, blast radius). Classify every difference as
     provably accidental vs intentional/uncertain. If copies already drifted in
     behavior, omit them and route them to `$x-review-audit`.
   - **Stop gate:** Omit anything uncertain—ambiguous owner, unverifiable
     claim, moving content required by a contract into a page that does not own
     it, unproven behavioral equivalence (error messages, ordering, panics,
     feature gates, lock/drop order, edge cases), speculative abstraction, mode
     flags, public/persisted/wire-format change, or unowned baseline overlap.
     Record omitted items for the report instead of guessing.
2. **Prepare the handoff worklist (never write `docs/audit.md`).** Group only
   verified safe items by coherent owning topic (docs) or duplication cluster
   (code), each naming exact paths, the existing owner, concrete source
   evidence, and required validation. If the worklist is empty, report that and
   stop without committing.
3. **Invoke `$x-fix` with explicit principles in the handoff prompt:**
   - **Logical correctness first / conservative only:** Execute only the listed
     safe items; if rechecking at current `HEAD` exposes any ambiguity, drift,
     or risk, skip that item and report it rather than guessing or merging.
   - **Strictly behavior-preserving:** The baseline is already green—do not
     manufacture a failing reproduction test, and do not alter observable
     behavior, public APIs, error messages, ordering, persisted/wire formats,
     or historical evidence.
   - **No registry pollution:** Do not create or update `docs/audit.md` `Open`
     entries for tidy items or skipped candidates; report suspected defects
     and drifted copies for `$x-review-audit`.
   - **Atomic per-item commits:** Process one topic/cluster at a time, sweep
     all incoming links/call sites in the same unit, validate against the
     recorded baseline (`git diff --check`, links/anchors, affected examples
     against source or a real command, and YAML/metadata for docs;
     fmt/lint/tests with required scratch isolation and no public API,
     persisted-format, or wire-format change for code), stage exact owned
     paths/hunks, and commit locally immediately. Leave versions and tags
     unchanged.

## Report

Committed topics/clusters (hashes and subjects in order), what moved or
consolidated, net line/duplication delta (for code), skipped uncertain items
and reasons, discrepancies or drifted copies routed to `$x-review-audit`, validation
vs baseline, confirmation versions/tags unchanged, and the untouched baseline.
