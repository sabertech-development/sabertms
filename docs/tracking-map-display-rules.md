# Tracking Map Display Rules

Tracking map display rules define when map visuals are safe, useful, and privacy compliant.

Define when maps are shown, when coordinates are hidden, when locations are approximate, and how stale or low-confidence locations are displayed. Prevent precise coordinate leakage for restricted loads, customers, facilities, drivers, or consent-limited tracking sources.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/tracking/export`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`

Test coverage includes map visibility, approximate location display, stale marker display, coordinate masking, permission denial, and customer-visible redaction. Map visibility must be disabled when the current user lacks Tracking permission, when the load is restricted, when consent-limited source policy blocks map use, or when showing the map would leak precise driver, customer, or facility coordinates.

Display rules:
- Precise map marker: internal permitted users only, current high-confidence location only.
- Approximate location display: city/state, facility zone, or corridor band when precise coordinates are restricted.
- Stale marker display: visually distinct stale state with last verified time and no route prediction.
- Low-confidence marker display: needs-review state and no automatic milestone claim.
- Customer-visible map: approximate only unless customer contract explicitly allows precise tracking.

Audit events include `tracking_map_display_redacted`, `tracking_map_display_rendered`, and `tracking_map_permission_denied`. Audit evidence must include actor, company id, load id, route, display mode, source confidence band, redaction reason, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
