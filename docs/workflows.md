# Codex Workflows

[AGENTS.md](../AGENTS.md) defines the shared repository instructions. Repository
skills live in `.agents/skills/`, where Codex discovers them from the repository
root and its subdirectories. Each skill has a `SKILL.md` with `name` and
`description`, plus `agents/openai.yaml` for its UI metadata and invocation policy.
The layout and invocation rules follow the [official OpenAI skills guide](https://learn.chatgpt.com/docs/build-skills).

These workflows support focused changes and bounded functional validation. Using
a skill does not grant permission to commit, push, deploy, or touch a live host
beyond the current task's authorization.

## Skills

In Codex, invoke a skill with `$skill-name` and put any scope in the same request.
The `x-` workflows retain their explicit-only policy through
`policy.allow_implicit_invocation: false` in each `agents/openai.yaml`.

| Skill | Purpose |
| --- | --- |
| [$x-tidy-docs](../.agents/skills/x-tidy-docs/SKILL.md) | Reconcile documentation, examples, and skill metadata with their sources |
| [$x-review](../.agents/skills/x-review/SKILL.md) | Report verified findings from the selected scope |
| [$x-fix](../.agents/skills/x-fix/SKILL.md) | Resolve confirmed registry findings, one validated commit per root cause |
| [$x-commit](../.agents/skills/x-commit/SKILL.md) | Review intended worktree changes and create atomic local commits |
| [$x-overhaul](../.agents/skills/x-overhaul/SKILL.md) | Reconcile docs, review, fix, and commit one scope under a single ledger |
| [$x-tidy-code](../.agents/skills/x-tidy-code/SKILL.md) | Merge duplicated code into its owner without changing behavior |

Every workflow is explicit-only and requires the user to select it.

`x-review` without a scope reviews the latest commit. `x-overhaul` without a scope
reviews the latest commit and continues through repairs, validation, and local
commits; `all` selects the whole repository. Both accept `all`, `N`, `staged`,
`worktree`, a revision, or a range. In an overhaul, `staged` or `worktree` also
selects the intended changes to commit; unrelated baseline work stays untouched.
Push requires task or session authorization. Neither workflow deploys or changes
versions automatically.

For example:

```text
$x-review staged
$x-review all
$x-overhaul
$x-overhaul 1
$x-commit .agents/skills docs/workflows.md
$x-tidy-docs docs/workflows.md
```

If a newly added skill does not appear, restart Codex. No user-level skill
installation or configuration change is required for these repository skills.

## Shared guides

The shared guides live under `docs/ai/`, and contain the repository-specific
contracts used by the skills. These guides govern
the workflows; product behavior remains documented in the [documentation index](README.md).

| Guide | Contents |
| --- | --- |
| [workflow-policy.md](ai/workflow-policy.md) | Preflight, ownership, atomic units, validation failure, dispositions |
| [commit-protocol.md](ai/commit-protocol.md) | Per-unit and final checks, staging, commit message, version/schema rules |
| [review-core.md](ai/review-core.md) | Subsystem map, review depth, evidence standard, audit registry rules |
| [lifecycle-patterns.md](ai/lifecycle-patterns.md) | Lifecycle, placement, networking, state, and secret invariants |
| [false-positive-guide.md](ai/false-positive-guide.md) | What is deliberately not a defect here |
| [host-validation.md](ai/host-validation.md) | Authorization, budget, isolation, evidence, and cleanup for live hosts |
| [pragmatic-engineering.md](ai/pragmatic-engineering.md) | The engineering lens the skills apply |

Findings are registered in the [audit registry](audit.md). Paths in shell examples
and code-formatted repository paths are relative to the repository root; Markdown
links are relative to the file containing them.
