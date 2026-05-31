# Tracking deletion policy

Tracking is evidence-first. Normal operator routes must not hard-delete tracking records or tracking evidence. Bad data is corrected, canceled, suppressed, archived from active views, or handled by a reviewed retention cleanup process while preserving audit history.

`TRACKING_HARD_DELETE_ROUTE_ALLOWED=false`

## Protected evidence

The following records are protected from normal operator hard deletion:

- Tracking events
- GPS pings
- Check calls
- ETA changes
- Location updates
- Milestones
- Exceptions
- Customer updates
- Provider webhooks
- Mobile events
- Carrier portal events
- Geofence events
- Provider settings
- Geofences
- Outbox rows
- Export evidence
- Attachments and document links tied to tracking evidence
- Audit rows

No normal API route may expose `DELETE /api/loadboard/loads/:id/tracking` or equivalent record-level hard delete behavior for these records.

## Allowed workflows

| Workflow | Backend contract value | Purpose | Audit operation |
| --- | --- | --- | --- |
| Correction event | `correction_event` | Record corrected value while preserving original event history. | `tracking_correction_recorded` |
| Suppression event | `suppression_event` | Suppress noisy or unsafe retry/failure visibility without deleting the source failure. | `tracking_failure_suppressed` |
| Archive from active views | `archive_from_active_views` | Remove terminal or inactive tracking evidence from default active operator views while keeping it searchable. | `tracking_record_archived` |
| Retention-controlled operations job | `retention_controlled_operations_job` | Evaluate expired retention windows outside normal request handling. | `tracking_retention_cleanup_evaluated`, `tracking_retention_cleanup_executed`, `tracking_retention_cleanup_denied` |

Normal operator workflows must prefer correction, cancel, suppress, or archive workflows over hard deletion.

## Hard deletion restriction

Hard deletion, if ever supported, is restricted to authorized administrative or compliance workflows outside normal operator request handling. It may run only after all of the following checks pass:

- authenticated administrative or compliance approver
- company scope
- expired retention window
- terminal load state where applicable
- no Legal hold
- no regulatory retention hold
- no open claim
- no customer, carrier, billing, document, insurance, or operational dispute
- no security investigation
- no unresolved STLoads reconciliation issue
- dry-run result reviewed and approved
- post-run audit evidence plan approved

If any check fails, the cleanup must be denied and audited with `tracking_retention_cleanup_denied`.

## Audit requirements

Every delete, correction, suppression, archive, cleanup evaluation, cleanup execution, and cleanup denial records:

- actor
- approver
- company
- route or job name
- workflow
- reason
- legal basis
- affected records
- retention window
- hold state
- dry-run result
- before/after summary
- correlation id
- timestamp
- post-run audit evidence

Corrections must include original value, corrected value, field name, reason, actor, timestamp, and affected event id. Suppressions must include failure id, suppression reason, actor, customer visibility impact, and retry state. Archive actions must include archive reason, actor, affected view, and how authorized users can find the archived record.

## Release blockers

Release is blocked when:

- any normal operator route can hard-delete tracking evidence
- deletion can run without authorized administrative or compliance workflows
- deletion can run under Legal hold, regulatory retention hold, claim, dispute, security investigation, or unresolved STLoads reconciliation
- correction, suppression, archive, cleanup evaluation, cleanup execution, or cleanup denial lacks audit evidence
- route documentation omits `TRACKING_HARD_DELETE_ROUTE_ALLOWED=false`
- protected evidence can disappear from audit, export, inspector, or retention history without trace

This policy governs local Saber TMS tracking evidence only. STLoads remains the loadboard of record.
