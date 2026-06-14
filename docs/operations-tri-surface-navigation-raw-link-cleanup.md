# Operations Tri-Surface Navigation And Raw-Link Cleanup

This cleanup freezes the navigation rules for Command Center (`/operations`), Search (`/search`), and Dashboard (`/dashboard`). Visible controls may navigate only to real browser pages, trigger safe API-backed buttons, download through explicit export flows, or remain disabled by permission state. Raw API-style anchors are not valid operator navigation.

No backend route was added. No build, push, deploy, or IBM action is part of this cleanup. This is local contract evidence for `operations_tri_surface_navigation_raw_link_cleanup`.

## Cleanup Rules

- raw /api links in anchors are blocked unless the control is an explicit safe download flow.
- mutation URLs in cards are replaced by buttons or operator-facing action labels.
- internal enum values are not shown in cards, tables, inspectors, empty states, exports, or action bars.
- SQL labels are not shown in normal operator copy.
- provider payload labels are not shown in normal operator copy.
- debug copy is not shown in normal operator copy.

## Navigation Inventory

| Surface | Control key | Visible control | Allowed mapping | Safe target | Operator copy | Disabled state |
| --- | --- | --- | --- | --- | --- | --- |
| command-center | command-center-related-record-link | related record link | browser-route | /loads/:id | Open source | Restricted records render without href. |
| command-center | command-center-audit-export-download | audit export action | safe-download | GET /api/operations/command-center/:item_id/audit/export | Download audit | Export action hidden unless `export_permitted`. |
| command-center | command-center-workflow-api-action | workflow route action | api-action-button | POST /api/operations/bulk-review | Review selected work | Disabled until records and permission are present. |
| search | search-result-open-action | selected result open action | api-action-button | POST /api/search/open | Open selected | Disabled when selected result is restricted. |
| search | search-scope-navigation | scope tab | browser-route | /search?scope=loads | Loads | Disabled by `can_use_scope` when permission is missing. |
| search | search-export-download | export download action | safe-download | GET /api/search/export | Export | Disabled without export permission or review confirmation. |
| dashboard | dashboard-drill-in-link | drill-in link | browser-route | /loads/:id | Open | Redacted or broken links render disabled. |
| dashboard | dashboard-inspector-api-action | inspector action | api-action-button | POST /api/dashboard/actions/create-task | Create task | Rendered only when `dashboard_inspector_action_controls` permits it. |
| dashboard | dashboard-export-download | export download action | safe-download | GET /api/dashboard/export | Export | Disabled without exportable records or permission. |

## Operator Copy Contract

API actions remain buttons, not anchors. Download flows may use API routes internally, but the visible label remains operator-facing, such as Export or Download audit. Browser navigation stays on real app routes like `/loads/:id`, `/search?scope=loads`, and `/dashboard?section=loads`. Permission-denied controls render disabled or hidden states instead of raw route text.

The local frontend contract test `operations_tri_surface_navigation_cleanup_blocks_raw_api_links_and_debug_copy` validates this file, source markers in `frontend/src/pages/operations.rs`, `frontend/src/pages/search.rs`, and `frontend/src/pages/dashboard.rs`, plus `apiroutes.md` without serving the app locally.
