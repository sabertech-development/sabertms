# Tasks merge and link workflow

## Scope

Add task merge and link workflow for production Tasks operations:

- Allow authorized users to link related tasks.
- Allow safe merge of duplicate tasks into a single retained task.
- Preserve comments, activity history, attachments, related entities, and audit records during merge.
- Record merge and link actions in the audit log.

## Routes

- `GET /api/tasks/:id/links` lists active related task links for the selected task.
- `POST /api/tasks/:id/links` creates a same-company related task link and records `task_link_create`.
- `POST /api/tasks/:id/merge` moves duplicate task evidence to the retained task, cancels the duplicate task, and records `task_merge`.
- `POST /api/tasks/:id/duplicate-review` records a permitted merge, link, suppress, or keep decision with a reason.
- `GET /api/tasks/:id/activity` remains the read route for activity history and merge/link audit visibility.
- `GET /api/tasks/:id/comments` remains the read route for comments moved to the retained task.
- `GET /api/tasks/:id/attachments` remains the read route for attachments moved to the retained task.

## Controls

Link, merge, and duplicate review mutations require task update permission, CSRF, idempotency where retryable, company scope, rate limiting, and audit writes. Merge requests require a non-blank reason and may include `expected_updated_at` to reject stale duplicate-task writes. Duplicate review requests require a non-blank reason and record `task_duplicate_review_merge`, `task_duplicate_review_link`, `task_duplicate_review_suppress`, or `task_duplicate_review_keep`.

STLoads remains the loadboard of record. This workflow only links and merges Saber TMS task records; it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
