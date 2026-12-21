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
| [$x-tidy-docs](../.agents/skills/x-tidy-docs/SKILL.md) | Reconcile documentation, examples, and skill metadata with their sources, committing each validated topic locally (versions unchanged) |
| [$x-review](../.agents/skills/x-review/SKILL.md) | Review vertically by category (security last), update [docs/audit.md](audit.md) incrementally without committing, and report results |
| [$x-fix](../.agents/skills/x-fix/SKILL.md) | Resolve confirmed registry findings vertically by category, one immediate validated commit per root cause |
| [$x-commit](../.agents/skills/x-commit/SKILL.md) | Review intended worktree changes and commit each coherent root-cause unit locally |
| [$x-overhaul](../.agents/skills/x-overhaul/SKILL.md) | Audit and repair one scope vertically by category (security last) in atomic local commits under a single ledger |
| [$x-tidy-code](../.agents/skills/x-tidy-code/SKILL.md) | Merge duplicated code into its owner cluster by cluster in validated local commits (versions unchanged) |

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

## Development and validation requests

For a focused change, identify the owning crate: `ttcore` for shared models
and engines, `tt-agent` for the host, `tt-ctl` for scheduling, and `tt` for the
CLI. For a lifecycle change trace both sides of the HTTP boundary and retries.
For engine or image changes, check stop versus delete in the [guest guide](guest-images.md).
For CLI or deployment changes, check CLI help, examples and the [deployment guide](deployment.md).

For a checks-only request, use the selected paths or the current task's pending
changes. Run the [checks for that change class](ai/commit-protocol.md#per-unit-validate-and-commit)
and report failures, skips and missing prerequisites such as `e2fsprogs`.
Keep the candidate and Git state unchanged. A deploy target is a live operation.

For explicitly authorized live verification, record the revision before
connecting. Use the [host policy](ai/host-validation.md) and applicable
[previous observations](README.md#validation-evidence) to choose bounded cases.
Report observed shutdown mode and guest readiness, confirm cleanup and the
state of pre-existing services, and distinguish experimental platform coverage.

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
