# Loads Role Management

Loads access is controlled through explicit permission tokens assigned by role. Role names describe operational responsibility; route authorization is enforced by backend permissions and mirrored by UI control visibility.

## Role Expectations

| Role | Expected use | Permissions |
| --- | --- | --- |
| Dispatcher | Create, update, assign, track, and hand off active loads. | `loads.read`, `loads.create`, `loads.update`, `loads.assign_carrier`, `loads.documents`, `loads.stloads` |
| Accounting | Review load financial events, export permitted data, and support billing readiness. | `loads.read`, `loads.accounting`, `loads.export`, `loads.documents` |
| Manager | Oversee active loads, exports, carrier assignment, STLoads actions, and exceptions without unrestricted admin configuration. | `loads.read`, `loads.create`, `loads.update`, `loads.assign_carrier`, `loads.accounting`, `loads.export`, `loads.documents`, `loads.stloads`, `loads.override` |
| Admin | Configure Loads behavior, feature flags, requirements, and every operational workflow. | `loads.admin` |
| Read-only | View load status, timeline, and non-sensitive operational detail. | `loads.read` |

Legacy compatibility remains available for existing accounts. `search.loads`, `search.read`, `search.export`, `search.accounting`, `search.documents`, and `search.admin` may satisfy equivalent Loads permissions where the backend policy explicitly allows them.

## Backend Route Permissions

| Route | Required permission |
| --- | --- |
| `GET /api/loadboard/search` | `loads.read` or compatible search read permission |
| `GET /api/loadboard/loads` | `loads.read` |
| `GET /api/loadboard/loads/:id` | `loads.read` |
| `GET /api/loadboard/loads/:id/events` | `loads.read`; accounting fields require `loads.accounting` |
| `GET /api/loadboard/loads/:id/documents` | `loads.read` or `loads.documents` |
| `POST /api/loadboard/loads` | `loads.create` |
| `PATCH /api/loadboard/loads/:id/status` | `loads.update` |
| `PUT /api/loadboard/loads/preferences` | `loads.update` |
| `POST /api/loadboard/loads/:id/tracking/events` | `loads.update` |
| `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements` | `loads.update` |
| `POST /api/loadboard/loads/bulk` | Operation-specific; status uses `loads.update`, bulk assign uses `loads.assign_carrier`, export uses `loads.export`, STLoads handoff uses `loads.stloads` |
| `GET /api/loadboard/loads/export` | `loads.export` |
| `POST /api/loadboard/stloads/push?load_id={load_id}` | `loads.stloads` |
| `POST /api/loadboard/stloads/webhooks/status` | System webhook route; not an operator role route |
| `POST /api/loadboard/loads/:id/documents` | `loads.documents` |
| `PATCH /api/loadboard/loads/:id/documents/:document_id` | `loads.documents` |
| `DELETE /api/loadboard/loads/:id/documents/:document_id` | `loads.documents` |
| `GET /api/loadboard/loads/requirements` | `loads.admin` |
| `PUT /api/loadboard/loads/requirements` | `loads.admin` |
| `GET /api/loadboard/loads/feature-flags` | `loads.admin` |
| `PUT /api/loadboard/loads/feature-flags` | `loads.admin` |

## UI Control Alignment

| UI control | Visibility rule |
| --- | --- |
| Search, filters, saved table state, and refresh | Show when `loads.read` is present. |
| New Load | Show when `loads.create` is present. |
| Status changes and tracking event entry | Show when `loads.update` is present and the load is mutable. |
| Bulk assign | Show when `loads.assign_carrier` is present and selected loads are eligible. |
| Export | Show when `loads.export` is present. |
| Document upload, replace, and delete | Show when `loads.documents` is present and the load/document state allows mutation. |
| Accounting fields | Show when `loads.accounting`, `loads.admin`, or compatible accounting permission is present. |
| STLoads actions | Show when `loads.stloads` is present, the load is eligible, and any required feature flag is enabled. |
| Admin configuration | Show only when `loads.admin` or compatible admin permission is present. |

The Loads UI must hide restricted controls before request time, but the backend remains the source of truth. Hidden controls are not an authorization boundary.

## Release Rules

Role changes must update this document, `apiroutes.md`, backend permission policy tests, and frontend permission visibility tests in the same change. Production release is blocked if any route is undocumented, any UI control appears without matching backend permission, or any backend permission is not represented in this role model.
