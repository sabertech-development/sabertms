Shipper master data governance defines owner, approval, and audit rules for production shipper records.

Runbook: `docs/shippers-master-data-governance.md`.

Rules: `legal_identity_source`, `operational_profile_source`, `customer_link_source`, `pickup_location_source`, `pickup_rule_source`, `access_rule_source`, `document_requirement_source`, `load_default_source`, `sensitive_instruction_source`, and `governance_exception_source`.

Contract: `ShipperMasterDataGovernanceRule`, `shipper_master_data_governance_rules`, `source_of_truth`, `governed_field`, `data_steward_role`, `accountable_owner_role`, `approval_required`, `approval_route`, `audit_operation`, and `stable_error`.

Purpose: Define source of truth for shipper master data. Assign data steward and accountable owner fields. Require approval for governed field changes. Audit governance decisions.

Stable errors: `shipper_master_data_governance_source_required`, `shipper_master_data_governance_steward_required`, `shipper_master_data_governance_owner_required`, `shipper_master_data_governance_approval_required`, and `shipper_master_data_governance_audit_required`.

Audit operation: `shipper_master_data_governance_update`.

Routes: `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

Run `scripts/shippers-master-data-governance-check.ps1` against `docs/shippers-master-data-governance.md`.

Shippers master data governance contract passed.
