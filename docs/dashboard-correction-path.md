# Dashboard Correction Path

Task 89 adds a protected Dashboard correction path for reversible actions and safe compensating actions. It does not add a migration, IBM deployment route, build step, commit, push, or deploy.

## API Route

- `POST /api/dashboard/actions/correction`

The route requires:

- Authenticated Saber session
- Company scope
- Dashboard admin permission
- `x-sabertms-csrf: dashboard.v1`
- `idempotency-key`
- Valid `record_kind` and `record_id`
- `action`
- `correction_kind`
- `reason`
- `audit_reference`

## Supported Actions

Reversal or correction is allowed for:

- Owner assignment
- Status updates
- Pins
- Escalation notes
- Manager notes
- Selected bulk changes

Direct undo is blocked for externally published load board actions such as STLoads push. Those actions require `correction_kind=compensating_action` so the record shows an auditable compensating path instead of pretending the external publication was silently reverted.

## Audit And Outcome

The correction route writes `dashboard_correction_recorded` audit evidence with action, correction kind, record kind, record id, reason, audit reference, replacement-value presence, selected-record count, actor, company, and correlation id. It also stores Dashboard action outcome evidence with safe operator copy:

- `Correction recorded`
- `Compensating action recorded`

The route does not silently revert records. It records the correction intent and evidence so downstream route-owned workflows can apply safe compensation under their existing permissions and audit controls.
