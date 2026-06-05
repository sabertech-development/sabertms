# Customer Export Controls

Customer export controls govern `GET /api/customers/export`. The route requires customer export permission, authenticated company scope, bounded filters, and backend redaction controls before streaming CSV.

Exports include only the allowlisted `customer_export_included_fields`. Restricted contact, financial, credit, rate, portal, and identifier fields are redacted when permission is missing. The backend computes `customer_export_controls_for_user` before export and returns `customer_export_redaction_control_failed` if sensitive-field controls fail.

Every successful export writes `customer_export` audit evidence with actor, filters, row count, `fields_included`, `redacted_fields`, `restricted_groups`, `redaction_controls_passed`, and correlation id. Audit failure returns `customer_export_audit_failed` so exports cannot bypass evidence.

This feature adds no IBM deployment route, external publication route, or STLoads mutation path. Run `scripts/customers-export-controls-check.ps1` after changing export fields, export permissions, redaction controls, CSV generation, route documentation, audit evidence, or customer privacy classification.
