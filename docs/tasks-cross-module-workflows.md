# Tasks cross-module workflows

Tasks cross-module workflows define how Saber TMS creates and completes local task work from operational source records. STLoads remains the loadboard of record; these workflows create, update, complete, and audit local Tasks records only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## Sources

Supported source modules are Loads, Tracking, Documents, EDI/Tenders, Load Boards, LTL Orders, Customers, Carriers, Shippers, Locations, Assets, Accounting, and Command Center.

Each supported source can create tasks through a task-owned source route or the generic task create route:

- Loads: `POST /api/tasks/loads/:load_id/tasks`
- Tracking: `POST /api/tasks/tracking/:tracking_event_id/tasks`
- Documents: `POST /api/tasks/documents/:document_id/tasks`
- EDI/Tenders: `POST /api/tasks`
- Load Boards: `POST /api/tasks/loadboard/:loadboard_event_id/tasks`
- LTL Orders: `POST /api/tasks`
- Customers: `POST /api/tasks`
- Carriers: `POST /api/tasks`
- Shippers: `POST /api/tasks`
- Locations: `POST /api/tasks`
- Assets: `POST /api/tasks`
- Accounting: `POST /api/tasks/accounting/:record_kind/:record_id/tasks`
- Command Center: `POST /api/tasks`
- Dashboard action: `POST /api/dashboard/actions/create-task`

Each supported source can complete tasks through the task update path or a source sync/complete route:

- `PATCH /api/tasks/:id`
- `POST /api/tasks/documents/:document_id/sync`
- `POST /api/tasks/tracking/:tracking_event_id/sync`
- `POST /api/tasks/accounting/:record_kind/:record_id/complete`
- `POST /api/tasks/loadboard/:loadboard_event_id/retry`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/status`

## Source Actions

Source-specific actions are:

- `request_tracking`
- `resolve_missing_pod`
- `review_tender`
- `follow_up_with_carrier`
- `clear_billing_hold`
- `confirm_appointment`

Workflow buttons must remain functional, permission-aware, and hidden when the action is not allowed. The browser must not show disabled source workflow controls that expose restricted route names, private ids, customer or carrier details, financial values, audit internals, credentials, tokens, provider payloads, or cross-company context. Hidden or unavailable workflow buttons must use the same permission names enforced by backend routes.

## Permissions

Create tasks from each supported source module requires `tasks.create` plus the matching source visibility permission where a source route needs it. Complete tasks from each supported source module requires `tasks.update`, `tasks.status`, or the matching source completion permission for source-specific sync routes.

Source permissions are:

- Loads, Tracking, EDI/Tenders, Load Boards, and LTL Orders: `search.loads`
- Documents: `search.documents`
- Customers and Command Center: `search.read`
- Carriers, Shippers, and Locations: `search.network`
- Assets: `search.assets`
- Accounting: `search.accounting`

## Audit

Every create or completion path writes route-owned audit evidence. Audit operations include `task_create`, `task_update`, `task_document_task_created`, `task_load_task_created`, `task_accounting_task_created`, `task_accounting_task_completed`, `task_tracking_task_created`, `task_loadboard_task_created`, and `task_cross_module_workflow_action`.

Stable route responses remain source-owned and task-owned: creates return the created task and link/source context where available, completion routes return the updated source link or task state, permission denials use stable forbidden responses, and missing or cross-company source records fail closed without creating placeholder tasks.
