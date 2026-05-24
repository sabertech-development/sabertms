# Dashboard Browser Support

## Scope

This matrix defines supported desktop browsers, supported mobile browsers, required dashboard verification workflows, and unsupported browser behavior for the operator dashboard.

Browser support is production readiness work. Missing manual QA evidence for a supported browser is a release blocker.

## Supported Desktop Browsers

Chrome: current stable and previous stable release on Windows.

Edge: current stable and previous stable release on Windows.

Firefox: current stable and previous stable release on Windows.

Safari: current stable and previous stable release on macOS.

## Supported Mobile Browsers

iOS Safari: current stable iOS release and previous major iOS release.

Android Chrome: current stable Android Chrome release and previous stable release.

Mobile support must preserve operator access to core dashboard data. Dense dispatch work remains optimized for desktop, but mobile must not trap scrolling, hide critical controls, or block safe read-only inspection.

## Verification Workflows

Manual QA must verify these workflows in every supported browser:

- scrolling: page scroll, left navigation scroll, horizontal table scroll, inspector sheet scroll, and modal body scroll
- tables: load console headers, row selection, horizontal overflow, sort controls, pagination controls, and empty states
- inspector: selected record hydration, recent selection restore, action visibility, action feedback, and close/open behavior
- filters: header search, filter chips, advanced filter drawer, date ranges, owner filters, customer filters, carrier filters, and loadboard scope filters
- modals: saved layout controls, reset confirmation, keyboard help, export confirmation where present, and destructive-action confirmation where present

## Route Coverage

Browser verification must exercise these dashboard routes:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/health`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `PUT /api/dashboard/layouts/:layout_id`
- `DELETE /api/dashboard/layouts/:layout_id`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/refresh`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `GET /api/dashboard/export`

## Unsupported Browser Behavior

Unsupported browsers may receive the same dashboard shell, but the application is not required to preserve advanced layout behavior. Unsupported browser behavior must remain safe:

- no demo or placeholder records
- no cross-company data exposure
- no hidden mutation controls becoming executable
- no credential, token, or stack trace display
- clear standard error state when a required browser capability is missing
- safe fallback to server-authenticated routes only

Internet Explorer and legacy WebView engines are unsupported.

## Evidence To Record

Record manual QA evidence before production deploy:

- browser and version
- operating system
- viewport size
- authenticated role
- workflow verified
- route families exercised
- pass or fail
- defect link or remediation owner
- release blocker status

## Production Gate

Dashboard browser support is complete only when:

- supported desktop browsers pass scrolling, tables, inspector, filters, and modals
- supported mobile browsers pass scrolling, tables, inspector, filters, and modals
- unsupported browser behavior is safe and documented
- failures are fixed or accepted outside v1 production scope
- release blocker items are closed before deploy
