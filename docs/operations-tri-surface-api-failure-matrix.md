# Operations Tri-Surface API Failure Matrix

This matrix freezes the failure-state contract for Command Center (`/operations`), Search (`/search`), and Dashboard (`/dashboard`). It covers success, loading, empty, degraded, unauthorized, forbidden, rate-limited, validation failure, server failure, and unavailable states for normal tab load, refresh, export, inspector, saved-view, alert, action, and bulk workflows.

No backend route was added. No build, push, deploy, or IBM action is part of this matrix. This is local contract evidence for `operations_tri_surface_api_failure_matrix`.

## State Rules

- success shows route-owned records or a successful route-backed action result.
- loading keeps the existing surface visible and shows pending copy.
- empty shows a plain empty state, never demo rows.
- degraded keeps usable existing or partial data visible with retry guidance.
- unauthorized routes redirect or show session-safe copy without leaking internals.
- forbidden routes show permission-safe disabled or unavailable states.
- rate-limited routes show retry guidance without exposing raw headers.
- validation failure shows operator-correctable copy without raw request internals.
- server failure shows plain-English recovery copy.
- unavailable routes keep the tab from going blank and preserve safe retry controls.

## Matrix

| Surface | Workflow | Route family | Failure coverage |
| --- | --- | --- | --- |
| command-center | tab load and refresh | GET /api/operations/command-center | Success uses `CommandCenterResponse`; loading uses Loading; empty uses No selection; degraded uses freshness labels; unauthorized and forbidden use denied state; rate-limited, validation failure, server failure, and unavailable use Command center unavailable, Freshness unavailable, retry, and standard state surfaces. |
| command-center | export, inspector, saved-view, alert, and bulk workflows | POST /api/operations/exports; GET /api/operations/saved-views; GET /api/operations/observability; GET /api/operations/activity; GET /api/operations/command-center/:item_id/permitted-actions; POST /api/operations/bulk-review | Export, inspector, saved-view, alert, and bulk controls use route-backed success evidence, loading copy, empty production copy, degraded state, not-permitted states, rate-limit copy, validation-failure copy, Route unavailable, retry availability, and inspector fallback instead of blank screens. |
| search | tab load, refresh, inspector, saved-view, alert, health, recent, and export workflows | GET /api/search; POST /api/search/open; GET /api/search/export; POST /api/search/export/review; GET /api/search/views; POST /api/search/views; PUT /api/search/views/:id; POST /api/search/views/:id/apply; POST /api/search/views/:id/reset; DELETE /api/search/views/:id; GET /api/search/alerts; POST /api/search/alerts; PUT /api/search/alerts/:id; DELETE /api/search/alerts/:id; POST /api/search/alerts/:id/test; GET /api/search/health; GET /api/search/recent | Search uses SearchResultsResponse, Searching, search_empty_state, degraded health states, authentication_required, forbidden, export_error_message for rate-limited export, invalid_query validation copy, Search unavailable, panel_error_message, retry shortcut behavior, can_use_scope permission denial, and the search-stack no-blank-screen shell. |
| dashboard | tab load, refresh, export, inspector, saved-view, alert, and action workflows | GET /api/dashboard; GET /api/dashboard/loads; GET /api/dashboard/exceptions; GET /api/dashboard/tasks; POST /api/dashboard/refresh; GET /api/dashboard/export; POST /api/dashboard/export/review; GET /api/dashboard/layouts; POST /api/dashboard/layouts; GET /api/dashboard/alert-rules; POST /api/dashboard/alert-rules; POST /api/dashboard/alert-rules/evaluate; GET /api/dashboard/records/:record_kind/:record_id; POST /api/dashboard/actions/create-task; POST /api/dashboard/bulk/review; POST /api/dashboard/bulk | Dashboard uses DashboardDataState, dashboard_loading, DashboardDataState::empty, dashboard-route-family-degraded, 401 and 403 action handling, Action unavailable, Record unavailable, dashboard_unavailable_errors, DashboardRouteFailureState::Unavailable, dashboard_route_failure_retry_href, permission-hidden copy, and the dashboard-route-failure-map fallback. |

## Leak Prevention

Failure copy must not expose stack traces, database errors, provider payloads, credentials, tokens, cookies, authorization headers, or raw correlation internals. Retry controls must use operator-facing labels and safe browser targets. Permission denial must be visible as disabled, hidden, or unavailable state without unexpected 401, 403, or 500 loops for permitted users.

The local frontend contract test `operations_tri_surface_api_failure_matrix_covers_routes_states_and_safe_copy` validates this file, source markers in `frontend/src/pages/operations.rs`, `frontend/src/pages/search.rs`, and `frontend/src/pages/dashboard.rs`, plus `apiroutes.md` without serving the app locally.
