---
name: x-tidy-code
description: Find duplicated and redundant code, extract each cluster vertically to its owning layer without changing behavior, and commit each validated cluster atomically as you go. Use only when the user explicitly invokes $x-tidy-code.
---

# Tidy code

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-tidy-code.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

Behavior-preserving refactor. It may move, merge, and delete code but must not
change observable behavior, public contracts, or persisted formats. Process
**one duplication cluster end-to-end and create one atomic local commit per
validated cluster immediately**—never pile up multi-cluster edits in the
working tree to split at the end. Leave versions and tags unchanged; never
push, amend, or rewrite history unless explicitly requested.

## Input

Optional paths or a named target (a crate, module, package, or symbol). With no
target, inventory the whole workspace and rank duplication by cost: lines
duplicated, number of copies, churn, and the blast radius of consolidating.
With a target, follow that code and the call sites that share its shape.

## Preflight

Run `git status --short --branch` and record the starting `HEAD` and baseline.
Build and run the tests and linters for the affected surface **before** any
edit and record the result—a clean baseline is the precondition for a
behavior-preserving refactor. Preserve unrelated edits throughout.

## Protocol

1. **Discover candidates (read-only).** Search for near-duplicate logic:
   copied-and-patched functions, parallel match/if chains, repeated literal
   tables, format strings and magic numbers, duplicated configuration parsing,
   and copy-pasted tests. Use structural search and `git log -S` for versions
   that diverged over time. Rank clusters by consolidation value; flag any copy
   that already drifted in behavior as a review finding instead of silently
   merging it.
2. **Process strictly one cluster end-to-end at a time:** For each cluster in
   order, finish all steps below and commit before editing the next cluster:
   - **Locate the owner:** Decide where the shared logic belongs by asking who
     already owns that responsibility (an existing module, crate, package, or
     utility layer). Prefer an existing seam over creating a new abstraction.
     Do not invent a `common`/`utils` dump, and never introduce an abstraction
     whose only caller set is the duplicates you are about to delete.
   - **Check the differences:** Classify differences as accidental (safe to
     converge) or intentional (encode them as a parameter, trait/interface, or
     documented variant). An intentional difference that cannot be expressed
     cleanly is a reason to leave the copies alone and report it.
   - **Refactor this cluster only:** Freeze the cluster's owned paths, extract
     the shared logic to the owner, keep public names and signatures stable,
     update every call site in the same change, remove now-dead code, and
     update docs/examples referencing the old shape. Keep behavior identical,
     including error messages, ordering, and edge cases encoded by tests.
   - **Verify:** Run formatting, linters, and focused tests (with isolated
     scratch directory where required by repository rules) and compare against
     the recorded baseline. Confirm no public API, persisted format, or wire
     format changed.
   - **Commit immediately:** Stage only the cluster's exact owned paths,
     inspect `git diff --cached` (including `--check`), and create one atomic
     local commit before starting the next cluster.
3. **Final check & report.** After the last cluster commit, run any remaining
   surface verification once if needed (reusing identical-state passes). Report
   each cluster, its locations before and after, what moved to which owner,
   intentional differences preserved, skipped clusters, net line and
   duplication delta, commit hashes and subjects in order, validation vs
   baseline, confirmation that versions and tags were left unchanged, and the
   untouched baseline.

## Stop conditions

Stop for a cluster when the shared extraction would change observable
behavior, require a public or persisted-format change, overlap unowned dirty
baseline, or need a new abstraction layer that the codebase does not already
justify. Leave that cluster untouched, report it, and continue with independent
safe clusters.
