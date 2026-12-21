---
name: x-tidy-docs
description: Reconcile repository documentation, examples, and skill metadata with the code and contracts they describe, one owning topic per immediate validated local commit. Use only when the user explicitly invokes $x-tidy-docs.
---

# Tidy documentation

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-tidy-docs.md` from the Git root if present.
Use the skill-specific rules for repository details such as checks or release
criteria. Apply them within the selected scope and the user's authorization.
Continue with the available rules when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

Documentation-only workflow. It may delete, rewrite, and move documentation
and must update every incoming reference in the same change. Process **one
coherent owning topic vertically and create one atomic local commit per
validated topic immediately**—never accumulate edits across unrelated topics in
the working tree to split at the end. Leave versions and tags unchanged; never
push, amend, or rewrite history unless explicitly requested (a composing
`$x-overhaul` tracks these commits under its ledger; `$x-commit` owns any
eligible version/tag finalization).

## Input

Optional paths. With no paths, inventory all tracked documentation: the root
README and contributor guidance, the documentation tree, examples, and project
skill instructions, repository skill rules and UI metadata, and include intended
new documents. With paths, follow those topics and their incoming references.

## Preflight

Run `git status --short --branch` and record the starting `HEAD` and baseline;
preserve unrelated edits throughout. Identify the documentation's owner—the
guide or contract authoritative for each topic—before editing.

## Protocol

1. **Inventory (read-only).** Start at the documentation index or map. List
   each page, its owning topic, and its intended readers. Mark stale,
   duplicated, orphaned, and unreferenced pages, and group work into coherent
   topic units so cross-references stay intact.
2. **Process strictly one owning topic end-to-end at a time:** For each topic
   unit in order, finish all steps below and commit before editing the next
   topic:
   - **Verify claims:** Check every disputed statement in this topic against
     its source: the implementation, tests, manifests and build files, recorded
     measurements, and contracts. Preserve the measured revision,
     configuration, units, and limits of historical results; do not restate old
     results as current guarantees. When the implementation contradicts an
     intended guarantee, report the discrepancy for review instead of silently
     rewriting the guarantee.
   - **Consolidate at the owner:** Freeze the unit's paths, keep each
     explanation with the page that owns the topic, and replace duplicated
     instructions elsewhere with links. Remove obsolete material only after
     checking every caller: Markdown links and anchors, doc includes, manifest
     and build paths, scripts, and skill prompts. Update navigation, incoming
     paths, and heading anchors in the same change.
   - **Preserve executables:** Keep runnable examples, fixtures, reproduction
     steps, and exact identifiers (paths, flags, version strings, API names)
     that a reader needs to reproduce a result.
   - **Validate:** Run `git diff --check`; resolve every changed relative link
     and `#anchor`; check affected examples against their source or a real
     command; validate changed YAML front matter and skill metadata.
   - **Commit immediately:** Stage only this unit's exact owned paths, inspect
     `git diff --cached` (including `--check`), and create one atomic local
     commit before moving to the next topic.
3. **Report.** Summarize each topic unit committed (hashes and subjects), what
   moved or changed, any claim that still lacks evidence or contradicts code,
   confirmation that versions and tags were left unchanged, and the untouched
   baseline.

## Stop conditions

Stop for a topic when a page's owner is ambiguous, when a stale claim cannot be
verified against current code, when edits overlap unowned dirty baseline, or
when consolidation would move content required by a contract into a page that
does not own it. Leave that topic untouched, report it, and continue with
independent topics.
