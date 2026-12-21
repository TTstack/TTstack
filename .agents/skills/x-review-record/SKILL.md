---
name: x-review-record
description: Persist review findings, verdicts, and dispositions into the findings registry as one registry-only local commit. Use only when the user explicitly invokes $x-review-record.
---

# Record findings

Before preflight, read `.agents/skill-rules/common.md` and then
`.agents/skill-rules/x-review-record.md` from the Git root if present.
Use the skill-specific rules for repository details such as the registry
path, entry format, severities, or disposition policy. Apply them within the
selected scope and the user's authorization. Continue with the available rules
when either file is absent.

Resolve all paths from the Git top level; Markdown links are relative to this
file. Read the invocation arguments from the user prompt.

`$x-review-record` is the only skill whose sole job is writing the findings registry
(`docs/audit.md` unless the project instructions name another). It consumes the
structured report produced by [`$x-review-audit`](../x-review-audit/SKILL.md) and creates
**one atomic registry-only local commit**. Change no other file, leave versions
and tags unchanged, and never push, amend, or rewrite history unless explicitly
requested.

## Input

The findings report from the current `$x-review-audit` run, handed off by
`$x-overhaul`, or supplied explicitly by the user (each finding with `id`,
`category`, `severity`, `location`, `trigger`, `outcome`, `evidence`,
`disposition`, plus registry verdicts). Optional finding IDs or paths narrow
what is recorded. Reject unknown options. With no report to record, report
that and stop; never invent entries.

## Preflight

Run `git status --short --branch` and record the starting `HEAD` and the
registry's staged, unstaged, and untracked state. If the registry has
uncommitted edits you do not own, stop and report instead of mixing them into
the commit.

## Protocol

1. **Open the registry** and use the entry format and severity rules it already
   follows (or those named in the repository's rules).
2. **Apply the report, preserving everything else:**
   - Add each confirmed finding to `Open`, deduplicated by root cause and
     ordered `CRITICAL -> LOW`; use `Won't Fix` or `Rejected` only where
     repository policy specifies that disposition, with the target, reason, or
     refutation from the report.
   - Apply registry verdicts: keep an entry whose disposition still holds,
     revise one whose basis changed, and remove or move one per repository
     policy when its defect no longer reproduces.
   - When composed inside `$x-overhaul` after `$x-fix`, record only what is
     still unresolved (blocked, awaiting a user decision, or a disposition);
     never re-add an entry that a fix commit already removed.
   - Preserve unrelated entries and the file's structure, and never clear the
     registry merely to empty `Open`.
3. **Create the registry only when designated.** If no registry exists, create
   it only when the project instructions or rules designate its path and
   format and there is at least one entry to record; never create an empty
   registry. Otherwise keep the findings in the report.
4. **Validate and commit.** Run `git diff --check` and confirm entry IDs are
   unique and the section structure is intact. Stage only the registry path,
   inspect `git diff --cached` (including `--check`), and create one local
   commit with the repository's configured identity and message conventions.
   If nothing changed, make no commit.

## Report

Entries added, revised, removed, or moved (grouped by category), the commit
hash and subject (or why none was created), any report item skipped and why,
and confirmation that no other file, version, or tag changed.
