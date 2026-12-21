# TTstack maintenance

Follow the [workflow policy](../../docs/ai/workflow-policy.md) for worktree
ownership and audit dispositions. Select checks for the affected platform and
change class from the [commit protocol](../../docs/ai/commit-protocol.md).
For an authorized live test, use the [host validation policy](../../docs/ai/host-validation.md).

For a patch that will be committed, apply the [review evidence](x-review-audit.md)
to each unit. Reuse unchanged checks and distinguish pre-existing failures
from those introduced by the unit. Check-only requests stop after reporting
the results and skipped prerequisites.
