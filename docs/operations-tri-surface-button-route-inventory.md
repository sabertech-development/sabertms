# Operations Tri-Surface Button And Route Inventory

This inventory freezes the visible control mapping for Command Center (`/operations`), Search (`/search`), and Dashboard (`/dashboard`). Every listed button, link, tab, filter, export control, saved-view control, alert control, inspector action, bulk action, and refresh action maps to one of four allowed outcomes: implemented API route, safe browser navigation target, local-only state change, or explicit permission-disabled state.

No backend route was added. No build, push, deploy, or IBM action is part of this inventory. This is local contract evidence for `operations_tri_surface_button_route_inventory`.

## Command Center

| Control key | Family | Mapping | Permission state |
| --- | --- | --- | --- |
| primary-search-refresh | button | GET /api/operations/command-center | Enabled with `search.read`; otherwise auth-disabled. |
| selected-related-records | link | /loads/:id, /tasks/:id, /documents/:id, /customers/:id | Records are redacted or disabled when permission-hidden. |
| queue-tabs | tab | operations_queue_tabs | Local-only tab filtering over already permitted queue data. |
| queue-filter-strip | filter | GET /api/operations/command-center?limit=75&sort=priority_desc | Server query remains tenant and permission scoped. |
| operations-export-controls | export-control | POST /api/operations/exports | Disabled without export permission. |
| command-center-saved-view-toolbar | saved-view-control | GET /api/operations/saved-views; PUT /api/operations/saved-views; DELETE /api/operations/saved-views/:view_id | Readable for authorized readers; mutation buttons require write permission. |
| observability-and-activity-alerts | alert-control | GET /api/operations/observability; GET /api/operations/activity | Visible only to authorized Operations readers. |
| selected-permitted-actions | inspector-action | GET /api/operations/command-center/:item_id/permitted-actions | Actions render only when returned as permitted. |
| bulk-review | bulk-action | POST /api/operations/bulk-review | Hidden or disabled without bulk-review permission. |
| command-center-refresh | refresh-action | GET /api/operations/command-center | Safe refresh for authorized readers. |

## Search

| Control key | Family | Mapping | Permission state |
| --- | --- | --- | --- |
| run-search | button | /search?q={query}&scope={scope} | Scope buttons are disabled when permission is missing. |
| selected-result-open | link | POST /api/search/open | Open action uses permission-scoped backend resolution. |
| scope-tabs | tab | /search?scope=all|loads|events|network|customers|carriers|locations | Individual scope tabs are disabled by `can_use_scope`. |
| query-status-date-sort-filters | filter | GET /api/search | Server applies tenant and permission filters. |
| export-review-and-download | export-control | GET /api/search/export; POST /api/search/export/review | Disabled without export permission. |
| saved-views-panel | saved-view-control | GET /api/search/views; POST /api/search/views; PUT /api/search/views/:id; POST /api/search/views/:id/apply; POST /api/search/views/:id/reset; DELETE /api/search/views/:id | Panel disabled without saved-view permission. |
| search-alerts-panel | alert-control | GET /api/search/alerts; POST /api/search/alerts; PUT /api/search/alerts/:id; DELETE /api/search/alerts/:id; POST /api/search/alerts/:id/test | Panel disabled without alert permission. |
| toggle-inspector-open-result | inspector-action | inspector_open and selected_result | Local-only inspector toggle over already redacted result payloads. |
| multi-select-export-review | bulk-action | POST /api/search/export/review | Review denies export when selected records are restricted. |
| query-refresh | refresh-action | GET /api/search | Safe refresh for authorized scopes. |

## Dashboard

| Control key | Family | Mapping | Permission state |
| --- | --- | --- | --- |
| command-strip-buttons | button | dashboard_command_strip_commands | Local command strip computes disabled state before mutation. |
| cross-module-drill-in | link | /loads/:id, /tasks/:id, /documents/:id, /customers/:id, /carriers/:id | Redacted and broken links are marked disabled. |
| dashboard-sections | tab | /dashboard?section={summary|loads|exceptions|tasks|health|activity} | Sections are filtered by server response and permission. |
| section-filter-toolbar | filter | GET /api/dashboard; GET /api/dashboard/loads; GET /api/dashboard/exceptions; GET /api/dashboard/tasks | Server applies Dashboard route permissions. |
| dashboard-export-review | export-control | GET /api/dashboard/export; POST /api/dashboard/export/review | Disabled without exportable records or permission. |
| dashboard-layouts | saved-view-control | GET /api/dashboard/layouts; POST /api/dashboard/layouts; PUT /api/dashboard/layouts/:layout_id; DELETE /api/dashboard/layouts/:layout_id | Layout mutations use the Dashboard permission registry. |
| dashboard-alert-rules | alert-control | GET /api/dashboard/alert-rules; POST /api/dashboard/alert-rules; POST /api/dashboard/alert-rules/evaluate | Alert actions are validated and permission checked. |
| dashboard-inspector-actions | inspector-action | POST /api/dashboard/actions/create-task; POST /api/dashboard/actions/assign; POST /api/dashboard/actions/status; POST /api/dashboard/actions/pin; POST /api/dashboard/actions/correction; POST /api/dashboard/actions/root-cause; POST /api/dashboard/actions/escalate; POST /api/dashboard/actions/shift-handoff; POST /api/dashboard/actions/push-loadboard; POST /api/dashboard/manager-notes | Actions render disabled or hidden unless permitted. |
| dashboard-bulk-preview-confirm | bulk-action | POST /api/dashboard/bulk/review; POST /api/dashboard/bulk | Preview is required before confirmed bulk mutation. |
| dashboard-refresh | refresh-action | POST /api/dashboard/refresh | Safe refresh uses the route permission registry. |

## Validation Rule

The local frontend contract test `operations_tri_surface_button_route_inventory_covers_visible_control_families` validates this file, `apiroutes.md`, and the source markers in `frontend/src/pages/operations.rs`, `frontend/src/pages/search.rs`, and `frontend/src/pages/dashboard.rs` without serving the app locally. A visible control family is release-blocking if it lacks an implemented route, a safe browser route, local behavior, or a permission-disabled state.
