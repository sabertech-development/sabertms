# Tasks document workflow integration

Saber TMS task document workflow integration keeps document follow-up work company-scoped and task-owned. STLoads remains the loadboard of record; these routes do not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Routes:

- `GET /api/tasks/documents/:document_id/tasks`
- `POST /api/tasks/documents/:document_id/tasks`
- `POST /api/tasks/documents/:document_id/sync`

Operator outcomes:

- Create tasks from missing, rejected, expired, or unreadable documents.
- Link document tasks back to the document record through durable `task_document_links` rows.
- Close or update document tasks when document status changes.
- Prevent cross-company document links by requiring the document row and task link to match the authenticated company boundary.

`POST /api/tasks/documents/:document_id/tasks` requires `tasks.create`, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket. The request accepts `issue_kind`, optional `title`, optional `priority`, optional `queue`, optional `assigned_user_id`, and optional `due_at`. Valid issue kinds are `missing`, `rejected`, `expired`, and `unreadable`. Created tasks use task type `document_request`, entity type `document`, source `document_workflow`, source record reference equal to the document id, and default queue `documents`.

`GET /api/tasks/documents/:document_id/tasks` requires task read permission and returns the linked task records plus their document link records. It fails closed with `task_document_cross_company_forbidden` when the document is not visible inside the authenticated company.

`POST /api/tasks/documents/:document_id/sync` requires `tasks.update`, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket. It updates link `document_status` values and resolves open document tasks when the document status normalizes to `received`. Problem statuses keep linked tasks open for operator work.

Audit events:

- `task_document_task_created`
- `task_document_link_created`
- `task_document_task_synced`

Migration: `backend/migrations/0046_task_document_links.sql`.
