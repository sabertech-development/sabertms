# Asset Data Ownership Labels

Asset data ownership labels are documented in `docs/assets-data-ownership-labels.md` and checked by `scripts/assets-data-ownership-labels-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/ownership-labels`
- `PUT /api/assets/:id/ownership-labels`
- `GET /api/assets/:id`

The workflow stores tenant-scoped section labels in `asset_data_ownership_labels`, surfaces `Ownership Labels` in the Asset inspector, and labels required sections with accountable owner groups: profile, ownership, availability, assignments, maintenance, compliance, documents, telematics profile, terminal, tasks, approvals, data quality, and audit. Each label routes task ownership through `task_route`, approval ownership through `approval_route`, data quality issues through `data_quality_route`, and audit ownership through `audit_scope`.

Stable errors include `asset_data_ownership_labels_reason_required`, `asset_data_ownership_labels_required`, `asset_data_ownership_section_required`, `asset_data_ownership_section_invalid`, `asset_data_ownership_section_duplicate`, `asset_data_ownership_section_missing`, `asset_data_ownership_accountable_owner_required`, `asset_data_ownership_labels_query_failed`, `asset_data_ownership_labels_update_failed`, and `asset_data_ownership_labels_audit_failed`.

This data ownership labels work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
