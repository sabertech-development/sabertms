# Tracking data quality dashboard

`GET /api/loadboard/loads/tracking/data-quality` surfaces Tracking data quality issues for the authenticated company. The dashboard is read-only, permission-gated by Tracking read access, rate-limited with the Tracking read bucket, and audited as `tracking_data_quality_dashboard`.

The response summarizes orphaned updates, missing provider ID, missing stop link, impossible timestamps, duplicate events, conflicting sources, stale closeout, missing consent, and invalid coordinates. Rows include load id, load number, issue category, issue count, detected timestamp, safe remediation action, and `bulk_review_route`.

The dashboard includes safe remediation actions that route operators toward review instead of silent mutation. Duplicate events point to bulk review suppression, missing consent points to consent review, invalid coordinates request a corrected location update, and stale closeout asks operators to refresh final tracking before billing handoff. The dashboard does not expose precise coordinates, provider payloads, credentials, financial data, restricted notes, or cross-company records.

Bulk remediation uses existing reviewed mutation routes such as `POST /api/loadboard/loads/bulk` or load-level tracking correction routes after permission checks and operator confirmation. STLoads remains the loadboard of record; this dashboard does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
