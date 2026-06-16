# Tasks checklists

Tasks checklists add task-level required and optional steps for operational work. Each checklist item records an item key, title, required state, required evidence state, evidence reference, completion blocker state, owner, due time, completion state, and audit history. STLoads remains the loadboard of record; checklist actions must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Routes

| Route | Purpose | Auth and controls | Audit operation |
| --- | --- | --- | --- |
| `GET /api/tasks/:id/checklist` | List checklist items for a company-scoped task. | Authenticated session, company scope, `tasks.read` or `search.read`, Tasks read rate limit. | Read-only route; no mutation audit. |
| `POST /api/tasks/:id/checklist` | Create a required or optional checklist item with owner, due time, evidence requirement, completion blocker, and optional initial completion state. | Authenticated session, company scope, `tasks.update`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, Tasks write rate limit. | `task_checklist_item_created` |
| `PATCH /api/tasks/:id/checklist/:checklist_item_id` | Update checklist title, key, required state, evidence reference, owner, due time, completion blocker, and completion state. | Authenticated session, company scope, `tasks.update`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, `expected_updated_at`, Tasks write rate limit. | `task_checklist_item_updated` or `task_checklist_item_completed` |

## Completion blocking

`PATCH /api/tasks/:id` blocks a move to `completed` while any required checklist item with `completion_blocker=true` is incomplete. Completion also blocks when a required evidence item is completed but has no required evidence reference. The stable field-level errors are `task_required_checklist_item_incomplete` and `task_required_checklist_evidence_missing`.

Rejected completion attempts write `task_checklist_completion_blocked` audit evidence with the task id and sanitized blocker references. Mutation audit history is also retained on each checklist row. Operators must attach required evidence before completing evidence-required checklist items.

## Validation

Checklist item titles are required on create and must stay under 200 characters. Evidence references must be nonblank and 500 characters or fewer when provided. Completing an item with `evidence_required=true` requires a nonblank evidence reference. Owners must be active users in the task company. Due times must use the supported task planning range.

## API log

Tasks checklists:
- `GET /api/tasks/:id/checklist`
- `POST /api/tasks/:id/checklist`
- `PATCH /api/tasks/:id/checklist/:checklist_item_id`
