# Asset Approval Workflows

Asset approval workflows are documented for production in this file and checked by `scripts/assets-approval-workflows-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/approvals`
- `PUT /api/assets/:id/approvals`
- `GET /api/assets/:id`

The workflow stores tenant-scoped approval evidence in `asset_approval_workflows` and surfaces `Approvals` in the Asset inspector. It requires approval for `retire`, `restore`, `assignment_override`, `compliance_override`, `maintenance_release`, and `dispatch_hold_override`, tracks approver, approval timestamp, reason, rejection note, route ownership, and approved effective state, and prevents unapproved protected command changes from taking effect by returning `asset_approval_required`.

Protected command guards cover `PUT /api/assets/:id/retirement`, `POST /api/assets/:id/retirement/restore`, `POST /api/assets/:id/assignments` when an override reason is supplied, `PUT /api/assets/:id/compliance-hold` release, `PUT /api/assets/:id/compliance` compliance-hold clearing, `PUT /api/assets/:id/maintenance-hold` release, and `PUT /api/assets/:id/dispatch-hold` release. Updates audit `asset_approval_workflow_updated`.

Stable errors include `asset_approval_action_required`, `asset_approval_action_invalid`, `asset_approval_status_required`, `asset_approval_status_invalid`, `asset_approval_reason_required`, `asset_approval_timestamp_invalid`, `asset_approval_approver_required`, `asset_approval_rejection_note_required`, `asset_approval_required`, `asset_approval_query_failed`, `asset_approval_workflow_query_failed`, `asset_approval_workflow_update_failed`, and `asset_approval_workflow_audit_failed`.

This approval workflow work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
