# Tracking Post-Deploy Smoke

Tracking post-deploy smoke is the release evidence contract for deployed-app validation. It documents what must be checked after a production deploy without adding new application routes or performing an IBM deploy from this task.

Add deployed-app smoke coverage for loading Tracking, filtering views, opening detail, manual update, check call, geofence event display, exception action, export, degraded state, and no blank screen. Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.

Route coverage:
- Browser route: /tracking
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `GET /api/loadboard/loads/tracking/export`

Test coverage includes smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting. Smoke evidence must include environment, image tag, tested user, route coverage, timestamp, screenshot or log pointer, company scope, permission role, and unresolved blocker notes.

Release behavior:
- A pass records `tracking_post_deploy_smoke_passed`.
- A blocked release records `tracking_post_deploy_smoke_blocked`.
- Missing evidence, stale evidence, route coverage mismatch, auth failure, blank screen, unsafe mutation failure, export failure, or degraded-state rendering failure must be treated as a release blocker until reviewed.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
