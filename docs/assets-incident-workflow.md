# Assets Accident And Incident Workflow

The asset accident and incident workflow records accident date, location, driver, load, police report, severity, injuries, tow state, claim linkage, and resolution for asset safety events.

## Routes

- `GET /api/assets/:id`
- `GET /api/assets/:id/incidents`
- `POST /api/assets/:id/incidents`
- `PATCH /api/assets/:id/incidents/:incident_id`

## Production Contract

- Store active events in `asset_incidents` with incident documents through `document_ids`.
- Permission-gate sensitive incident details: police report and injuries require `assets.incidents.sensitive`, `assets.sensitive`, `assets.admin`, or `search.admin`.
- Reject writes to sensitive fields without the sensitive permission using `asset_incident_sensitive_forbidden`.
- Require claim linkage when an incident is `claim_pending`.
- Audit incident updates with `asset_incident_audit_event`, `asset_incident_created`, and `asset_incident_updated`.
- Surface incidents in the asset inspector at `/assets?selected_id={asset_id}`.
