# Tasks attachments

Saber TMS task attachments are task-owned metadata records for files already accepted by the storage and scan path. STLoads remains the loadboard of record; task attachments must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

GET /api/tasks/:id/attachments
POST /api/tasks/:id/attachments
GET /api/tasks/:id/attachments/:attachment_id/download
DELETE /api/tasks/:id/attachments/:attachment_id

`GET /api/tasks/:id/attachments` returns active attachment metadata for the task inspector.

`POST /api/tasks/:id/attachments` attaches permitted documents, images, and files to a task by recording validated metadata: safe file name, allowed content type, size from 1 byte through 25 MB, storage key, and clean virus scan state.

`GET /api/tasks/:id/attachments/:attachment_id/download` returns a permissioned download target and attachment metadata. It audits the download request.

`DELETE /api/tasks/:id/attachments/:attachment_id` soft-removes an attachment metadata row and keeps audit history intact.

## Controls

Attach permitted documents, images, and files to a task. Enforce file type, file size, virus scanning, and tenant isolation rules. Show attachment metadata in the inspector. Audit upload, download, and removal.

Upload and removal require authentication, company scope, task comment permission, `x-sabertms-csrf: tasks.v1`, and the Tasks write rate-limit bucket. Reads require task read permission and company scope. All queries include `company_name` and `task_id`; cross-company attachment ids return `not_found`.
