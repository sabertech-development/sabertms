# Tasks quick create

Tasks quick create uses the existing task-owned `POST /api/tasks` API to create a local Saber TMS follow-up task from high-traffic operator contexts.

STLoads remains the loadboard of record. Quick create creates local Saber TMS task workflow records only and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## API

- `GET /api/auth/session`
- `POST /api/tasks`

No separate quick-create mutation route is added. The browser quick-create entry points all post to `POST /api/tasks` with `x-sabertms-csrf: tasks.v1` and `idempotency-key`.

## Entry Contexts

Quick create is available from:

- global header
- Command Center
- Loads
- Tracking
- Documents
- EDI/Tenders
- Load Boards
- LTL Orders
- Customers
- Carriers
- Shippers
- Locations
- Assets
- Search

Each context pre-fills the source kind and source id when available. Context defaults map to task type, priority, and queue before the request is sent.

## Defaults

The browser uses source prefill to send task type, priority, queue, title, source record kind, and source record id. `POST /api/tasks` still owns company scope, owner defaults, team routing, assignment-rule fallback, source validation, and persistence.

Examples:

| Context | Source | Task type | Priority | Queue |
| --- | --- | --- | --- | --- |
| global header | task | general_follow_up | normal | general |
| Command Center | task | general_follow_up | normal | general |
| Loads | load | load_follow_up | normal | dispatch |
| Tracking | tracking | tracking_check | high | tracking |
| Documents | document | document_request | normal | documents |
| EDI/Tenders | edi_tender | tender_follow_up | high | tenders |
| Load Boards | loadboard | stloads_sync_issue | high | stloads_exceptions |
| LTL Orders | ltl_order | ltl_follow_up | normal | ltl |
| Customers | customer | customer_update | normal | customer_service |
| Carriers | carrier | carrier_call | normal | carrier |
| Shippers | shipper | general_follow_up | normal | general |
| Locations | location | general_follow_up | normal | general |
| Assets | asset | compliance_review | high | compliance |
| Search | task | general_follow_up | normal | general |

## Safety Contract

`POST /api/tasks` enforces required-field validation for title, source type, task type, priority, queue, due date, assignee, and related entity. It rejects permission denial before writes, prevents duplicate active tasks with `duplicate_active_task`, requires idempotency for retry safety, and writes `task_create` audit events after successful creation.

The quick-create UI must not bypass backend validation, duplicate prevention, idempotency, tenant isolation, or audit events. Failed creates must preserve the operator's context so they can correct the task without losing the source record.

## Release Evidence

Before release signoff, verify required-field validation, source prefill, owner defaults, permission denial, duplicate prevention, idempotency, audit events, route documentation, and every listed entry context.

Run `npm run test:tasks:quick-create` before release signoff. Expected output is `Tasks quick create validation passed.`
