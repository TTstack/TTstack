# Working on TTstack

TTstack is a small, general-purpose VM and container manager. Favor reliable
core lifecycle behavior and a simple operator experience over new abstractions
or optional subsystems. User identity, application installation, and business
policies belong to callers, not to TTstack.

## Scope and ownership

- `crates/core` (`ttcore`): shared API models, engines, storage, and networking.
- `crates/agent` (`tt-agent`): host-local lifecycle and persistent runtime state.
- `crates/ctl` (`tt-ctl`): scheduling, environment lifecycle, fleet state, and UI.
- `crates/cli` (`tt`): user commands, image recipes, and deployment tooling.

Linux x86_64 is the supported host platform. Keep the host implementation focused
on QEMU/KVM, Firecracker, and Docker/Podman. The restored FreeBSD Bhyve/Jail
paths are experimental; see [compatibility](docs/compatibility.md#experimental-freebsd-restoration).
Report unverified combinations clearly.

## Development and verification

Read [README.md](README.md) and the relevant [documentation](docs/README.md).
Use the Rust toolchain already installed on the host as-is; do not check for or
update to a newer official release, and no minimum compiler version is declared. Keep `Cargo.lock` consistent with dependency edits.

Changes map to focused tests and workspace checks. Formatting, Clippy, and tests
are defined in [.github/workflows/ci.yml](.github/workflows/ci.yml).
Documentation-only edits need link, example, and diff checks rather than a full
Rust build. Do not introduce tests that merely repeat documentation wording.

Check lifecycle changes for partial failure and retries. A timeout does not prove
that creation failed. Stop retains disks but not VM memory; delete is destructive.
API owner labels are not authorization. VM process readiness is not application
readiness. Shared API changes may require agent/controller capability checks.

Keep repository documentation, instructions, and commit messages in English.
Respond to the user in their language. Preserve unrelated work and use the
current task's authorization for commits, pushes, and remote operations; these
files do not independently authorize deployment or changes to other repositories.

## Skills

Project skills live under `.agents/skills/<name>/SKILL.md` and require explicit
invocation. Arguments are plain prompt text.

| Skill | Input | Result |
|---|---|---|
| [`$x-tidy`](.agents/skills/x-tidy/SKILL.md) | Optional `docs`/`code` mode, paths, or target. | Conservatively reconciles verified docs and provably safe code duplicates per validated local commit (versions unchanged). |
| [`$x-review`](.agents/skills/x-review/SKILL.md) | Uncommitted changes by default (`git diff HEAD`), `N` (`git diff HEAD~N`), a commit sha (`git diff <sha>`), or `all`. | Composes `$x-review-audit` → `$x-review-record`: audits, then persists the findings in one registry-only local commit. |
| [`$x-review-audit`](.agents/skills/x-review-audit/SKILL.md) | Same scopes as `$x-review`. | Reviews vertically by category (security last) and reports structured findings; strictly read-only. |
| [`$x-review-record`](.agents/skills/x-review-record/SKILL.md) | The `$x-review-audit` findings report (optionally narrowed by ID or path). | Persists findings and dispositions into [`docs/audit.md`](docs/audit.md) as one registry-only local commit. |
| [`$x-fix`](.agents/skills/x-fix/SKILL.md) | Open audit entries, review findings, or owned uncommitted units. | Fixes and atomically commits each validated root cause or unit vertically by category. |
| [`$x-bump-version`](.agents/skills/x-bump-version/SKILL.md) | Optional scope (`all`, `N`, or a commit sha) or explicit target. | Checks version-bump eligibility and creates at most one local bump commit (and optional tag). |
| [`$x-overhaul`](.agents/skills/x-overhaul/SKILL.md) | Same scopes as `$x-review`. | Composes `$x-tidy` → `$x-review-audit` → `$x-fix` → `$x-review-record` → `$x-bump-version` over one scope under a single ledger. |

These skills are user-invoked only. Commits are local; push, PR, tag, and
history rewrites require the user's explicit request.

## Live systems

Run bounded functional VM testing on an authorized host only. Prefer local unit
checks first. Keep remote tests bounded and isolated from existing services.
For the authorized test machines, an approximate ceiling of 50% of host CPU and
memory is a practical functional-test budget, accounting for existing load.
No stress testing is part of the normal workflow.

Never hard-code operator credentials or private host inventories in workflows.
Keep administrative keys out of logs and reports. Track and clean up only the
resources created by the task; do not reset host networking or stop other guests.

## Documentation and workflows

Each behavior has one maintained description, linked from `docs/README.md`.
Dated validation reports describe their tested revision and limitations, not a
promise about every platform. Update examples and incoming links with API or path
changes. Keep Codex skills focused and link to the shared
guides under [docs/ai/](docs/workflows.md#shared-guides) rather than copying
them. See the [workflow index](docs/workflows.md).
