# EDI tender dependency map

This document defines cross-area prerequisites for the EDI / Tenders workflow. It adds no runtime route. It governs release readiness, implementation tracker labeling, route ownership review, and production signoff for existing Saber TMS EDI tender routes.

STLoads remains the loadboard of record. Dependency mapping may reference STLoads handoff readiness, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## Dependency Areas

| Dependency | Label | V1 status | Required before production |
| --- | --- | --- | --- |
| Loads | `depends on: Loads` | v1 release blocker | Tender accept and local load creation must preserve company scope, idempotency, concurrency, audit, related load links, and rollback evidence. |
| Tasks | `depends on: Tasks` | v1 release blocker | Tender follow-up tasks must use `POST /api/dashboard/actions/create-task` or approved task routes with company scope, owner, priority, due date, audit, and no placeholder tasks. |
| Documents | `depends on: Documents` | v1 release blocker | Tender payload, BOL, rate confirmation, POD, and customer document links must not be displayed or exported unless document permissions and redaction are enforced. |
| Loadboards | `depends on: Loadboards` | v1 release blocker | Accepted tenders must remain local until an operator explicitly uses approved STLoads handoff routes such as `POST /api/loadboard/stloads/push?load_id={load_id}`. |
| auth | `depends on: auth` | v1 release blocker | Session, company scope, permission, CSRF, idempotency, rate limits, and partner scope must be enforced before tender data or actions are exposed. |
| notifications | `depends on: notifications` | hardening unless required by customer SLA | Deadline, response failure, partner failure, and owner alerts must be route-owned and must not fabricate tender rows. |
| pricing | `depends on: pricing` | v1 release blocker for accept decisions that expose rate or margin | Pricing review, rate visibility, margin visibility, and export fields must follow `loads.tenders.pricing`, `loads.tenders.margin`, accounting, and admin permissions. |
| capacity | `depends on: capacity` | v1 release blocker for accept decisions that require capacity approval | Capacity review and assignment readiness must block accept when capacity is required but not approved. |
| partner integrations | `depends on: partner integrations` | v1 release blocker | Inbound tender parsing, outbound response, acknowledgments, partner health, duplicate handling, replay, and dead-letter ownership must have route contracts and failure handling. |
| payload storage | `depends on: payload storage` | v1 release blocker | Raw payload, parsed payload, payload references, retention, legal hold, redaction, and export exclusion rules must be enforced. |
| database migrations | `depends on: database migrations` | v1 release blocker | Tender tables, indexes, partner isolation, events, response records, rules, dead-letter records, rollback notes, and migration verification must be complete. |
| exports | `depends on: exports` | v1 release blocker | CSV export must use backend filters, permissions, audit, streaming response, and restricted-field exclusion. |

## Route Dependencies

| Route | Dependency labels |
| --- | --- |
| `GET /api/loadboard/loads/tenders` | `depends on: auth`, `depends on: partner integrations`, `depends on: payload storage`, `depends on: database migrations` |
| `GET /api/loadboard/loads/tenders/:tender_id` | `depends on: auth`, `depends on: partner integrations`, `depends on: payload storage` |
| `GET /api/loadboard/loads/tenders/:tender_id/events` | `depends on: partner integrations`, `depends on: payload storage`, `depends on: database migrations` |
| `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` | `depends on: auth`, `depends on: payload storage` |
| `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` | `depends on: auth`, `depends on: payload storage` |
| `GET /api/loadboard/loads/tenders/export` | `depends on: auth`, `depends on: exports`, `depends on: payload storage`, `depends on: database migrations` |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | `depends on: Loads`, `depends on: pricing`, `depends on: capacity`, `depends on: auth`, `depends on: database migrations` |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | `depends on: partner integrations`, `depends on: auth`, `depends on: database migrations` |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | `depends on: partner integrations`, `depends on: auth`, `depends on: payload storage` |
| `POST /api/dashboard/actions/create-task` | `depends on: Tasks`, `depends on: auth`, `depends on: notifications` |
| `POST /api/loadboard/stloads/push?load_id={load_id}` | `depends on: Loadboards`, `depends on: Loads`, `depends on: auth` |

## V1 Release Blockers

V1 release blocker dependencies are Loads, Tasks, Documents, Loadboards, auth, pricing, capacity, partner integrations, payload storage, database migrations, and exports. Notifications may move to hardening only when customer deadline handling is not part of the accepted v1 workflow and the deferral is approved.

Do not mark the EDI / Tenders tab production ready while a v1 release blocker is missing, undocumented, untested, or owned by an unresolved external route contract.

## Implementation Tracker Labels

Keep dependency labels visible in the implementation tracker for every EDI / Tenders task. Required labels include:

- `depends on: Loads`
- `depends on: Tasks`
- `depends on: Documents`
- `depends on: Loadboards`
- `depends on: auth`
- `depends on: notifications`
- `depends on: pricing`
- `depends on: capacity`
- `depends on: partner integrations`
- `depends on: payload storage`
- `depends on: database migrations`
- `depends on: exports`

The tracker must not treat UI work as production ready until backend route contracts, permissions, tenant scope, partner scope, redaction, route documentation, tests, degradation behavior, and migration prerequisites are complete for every dependency it reads or mutates.

## Ownership Review

Update dependencies when route contracts or workflow ownership changes. A route contract change includes a new route, removed route, changed permission, changed request field, changed response field, changed error name, changed middleware order, changed idempotency behavior, changed redaction behavior, or changed migration prerequisite.

A workflow ownership change includes moving ownership between Loads, Tasks, Documents, Loadboards, auth, notifications, pricing, capacity, partner integrations, payload storage, database migrations, or exports. The dependency map must be reviewed before the work item can move to production-ready.
