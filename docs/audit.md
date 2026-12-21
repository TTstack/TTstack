# Audit Findings

> Maintained by `$x-review-record` and `$x-fix` (and `$x-overhaul` through them).
> Entry format and severities: [review core](ai/review-core.md#5-audit-registry).
> Dated design-review dispositions and resolved history live in Git and the
> dated validation reports; this registry keeps only current findings.

## Open

None.

---

## Won't Fix

### [LOW] ctl-backup: reservation and forwarding intent are not one durable write
- **Where**: `crates/ctl/src/backup.rs` (`mutation`)
- **What**: `put_host` (reservation) and `put_vm` (forwarding intent) are two autocommitted writes; a crash between them leaves an orphan over-reservation without intent.
- **Reason**: residue is conservative-direction only (never intent without reservation), bounded to one VM root, and self-heals on the next host snapshot via absolute recomputation; an offline host cannot receive placement anyway. The marginal gain does not justify churn in the backup mutation critical path; `put_backup_observation` remains the transactional discipline for the observation path.

---

## Rejected

*None.*
