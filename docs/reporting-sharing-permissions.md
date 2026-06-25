# Reporting Sharing And Permissions

Reporting shares are company-scoped access records for presets, report runs, and export references. Sharing never creates cross-company access and never bypasses restricted finance permission checks.

## Routes

- `GET /api/finance/reports/shares` lists shares owned by the current reporting user.
- `POST /api/finance/reports/shares` creates a user, team, or role scoped share for a preset, run, or export.
- `PATCH /api/finance/reports/shares/:share_id` updates target scope, target reference, permission level, expiration, or access review state.
- `DELETE /api/finance/reports/shares/:share_id` revokes a share immediately by setting `revoked_at` and access review state `revoked`.

## Controls

Shares store owner, shared-with target, inherited permission level, optional expiration, access review state, and revocation state. Export permission shares do not grant restricted field access unless the recipient also has the required restricted finance permission at delivery/read time.

## Safety

All mutation routes require authenticated company scope, finance CSRF, reporting run permission, owner predicates, resource validation, audit, and stable redacted errors. Restricted report runs and exports require restricted finance permission before a share can be created. Revoked shares are excluded from active resource predicates immediately.
