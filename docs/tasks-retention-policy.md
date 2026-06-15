# Tasks Retention Policy

## Scope

Tasks retention policy applies to task records, task comments, activity events, task attachments, exports, task notifications, and audit rows used by the Saber TMS task workflow.

Align retention with company and compliance requirements, including company and regulatory requirements. A legal hold, customer hold, tax hold, billing hold, insurance hold, security hold, or regulatory retention hold overrides the standard cleanup windows. Held task data must not be deleted, anonymized, or detached from related records until the hold is released and audited.

STLoads remains the loadboard of record. Task retention governs Saber TMS workflow rows and does not publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

## Route Controls

`GET /api/tasks/retention-policy` returns the task retention contract for authorized compliance users and records `task_retention_policy_read` audit evidence.

`PUT /api/tasks/:id/legal-hold` applies or releases a task hold with a required reason and hold class. Applied holds write `task_legal_hold_applied`; releases write `task_legal_hold_released`. Supported classes include legal hold, customer hold, tax hold, billing hold, insurance hold, security hold, and regulatory retention hold.

`POST /api/tasks/:id/archive` and `POST /api/tasks/:id/restore` require archive authority, CSRF, optional stale-write guard, and a reason before writing `task_archive` or `task_restore`.

`POST /api/tasks/:id/delete-attempt` records attempted hard deletion without exposing a hard-delete route. Active legal hold writes `task_delete_denied` and returns `task_legal_hold_blocks_delete`; normal unapproved operator attempts write `task_delete_denied` and return `task_hard_delete_not_allowed`; approved cleanup evidence may be recorded as `task_delete_approved_cleanup` without adding `DELETE /api/tasks/:id`.

## Retention Classes

Task records:

- Data: `tasks` rows and company-scoped task identity, title, status, priority, queue, task type, related entity, assignment, due date, source, created timestamp, and updated timestamp.
- Retention: 7 years after task completion, cancellation, or closure when tied to load, accounting, claim, document, customer, carrier, STLoads sync, or exception workflow.
- Reason: operational accountability, customer support, carrier support, claims support, billing support, STLoads reconciliation, and dispute review.
- Affected routes: `GET /api/tasks`, `GET /api/tasks/:id`, `POST /api/tasks`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/activity`, and task rows surfaced through `GET /api/dashboard/tasks`.

Task comments:

- Data: `task_comments` rows with task id, company name, author user id, body, created timestamp, and updated timestamp.
- Retention: 7 years when attached to retained task records; 24 months for non-sensitive closed internal coordination comments when legal, regulatory, billing, claim, customer, carrier, and STLoads reconciliation holds do not apply.
- Reason: operator decision history, handoff context, escalation review, and audit reconstruction.
- Affected routes: `GET /api/tasks/:id/comments` and `POST /api/tasks/:id/comments`.

Activity events:

- Data: current route-owned task activity responses and future durable task activity rows for task create, update, assignment, priority, due date, status, escalation, link, comment, export, and bulk actions.
- Retention: 7 years for mutation, assignment, escalation, status, claim, billing, document, and STLoads sync activity; 24 months for read-only activity telemetry that is not part of a retained business record.
- Reason: task workflow reconstruction, incident response, compliance review, and operator accountability.
- Affected route: `GET /api/tasks/:id/activity` and planned durable task activity storage.

Task attachments:

- Data: `task_attachments` metadata, scan status, storage key reference, content type, file size, creator, created timestamp, removed timestamp, and download audit evidence.
- Retention: 7 years when attached to retained freight, billing, claim, document, customer, carrier, STLoads sync, or exception tasks; 24 months for non-sensitive removed internal coordination attachments when no hold applies.
- Reason: operational proof, document support, claim review, billing evidence, and security review.
- Affected routes: `GET /api/tasks/:id/attachments`, `POST /api/tasks/:id/attachments`, `GET /api/tasks/:id/attachments/:attachment_id/download`, and `DELETE /api/tasks/:id/attachments/:attachment_id`.

Exports:

- Data: task export audit metadata in `search_audit_log`; CSV files are streamed and are not stored by Saber TMS unless a future export archive route is added.
- Retention: 24 months for export audit metadata.
- Reason: export permission review, data-access traceability, and security review.
- Affected route: `GET /api/dashboard/export?section=tasks` and planned `GET /api/tasks/export`.

Task notifications:

- Data: task notification rows, recipient user id, unread state, dedupe key, route target, notification kind, title, body, created timestamp, and read timestamp.
- Retention: 180 days for read notification rows and 24 months for unread or audit-relevant notification rows tied to retained tasks.
- Reason: operator delivery review, escalation evidence, due-soon evidence, and notification abuse investigation.
- Affected routes: `GET /api/tasks/notifications`, `PATCH /api/tasks/notifications/:id/read`, `PATCH /api/tasks/notifications/:id/unread`, and `POST /api/tasks/notifications/run-due`.

Audit rows:

- Data: task-scoped `search_audit_log` rows for create, update, assign, reassign, comment, attach, escalate, complete, cancel, archive, restore, export, delete attempts, rate-limit, dashboard compatibility actions, and planned task-owned assignment/status/priority/due-date/escalation/bulk routes.
- Retention: 7 years for mutation audit rows and 24 months for export-only or rate-limit-only audit rows unless a hold applies.
- Reason: route accountability, operator action review, compliance support, security review, and incident response.
- Affected routes: `GET /api/tasks/retention-policy`, `PUT /api/tasks/:id/legal-hold`, `POST /api/tasks/:id/archive`, `POST /api/tasks/:id/restore`, `POST /api/tasks/:id/delete-attempt`, `POST /api/tasks`, `PATCH /api/tasks/:id`, `POST /api/tasks/:id/comments`, `GET /api/dashboard/export?section=tasks`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/bulk`.

## Holds

Retention holds are company-scoped and must apply to the complete task record family: `tasks`, `task_comments`, `task_attachments`, `task_notifications`, task activity events, task-scoped `search_audit_log`, task export audit metadata, and related load, document, accounting, message, customer, carrier, or STLoads reconciliation references when they explain the held task.

Cleanup must skip any task under legal hold or regulatory retention hold. Until a durable task-hold table or route exists, holds are inherited from the related business record, company legal matter, customer dispute, billing dispute, insurance review, claim, carrier settlement, or STLoads reconciliation record. Hold release does not delete data immediately; it only makes the task eligible for the next scheduled cleanup task if the retention window has expired.

## Cleanup Task

A scheduled cleanup task should run outside request handling. Code Engine scheduled jobs or an operations-controlled database job may execute cleanup after verifying company scope, retention window, task state, related record state, and hold status.

Cleanup SQL must be conservative:

```sql
-- Export-only task audit metadata after 24 months.
delete from search_audit_log
where route = 'GET /api/dashboard/export?section=tasks'
  and created_at < now() - interval '24 months'
  and not exists (
      select 1
      from tasks
      where search_audit_log.record_id = tasks.id::text
        and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
  );

-- Closed non-held task comments after the retained comment window.
delete from task_comments
where created_at < now() - interval '7 years'
  and exists (
      select 1
      from tasks
      where tasks.id = task_comments.task_id
        and tasks.company_name = task_comments.company_name
        and tasks.status in ('completed', 'cancelled', 'closed', 'done')
  );
```

Permanent deletion of task records, mutation audit rows, escalation evidence, claim-related tasks, billing review tasks, document request tasks, STLoads sync issue tasks, or comments containing operational decisions requires a separately reviewed cleanup migration or job plan. The plan must prove that the task is closed or cancelled, the retention window has expired, no legal hold exists, no regulatory retention hold exists, and no open claim, billing dispute, invoice, carrier settlement, customer dispute, insurance review, document issue, or STLoads reconciliation remains.

Prevent unauthorized hard deletion. Request-time task routes must prefer cancel, archive-scope filtering, attachment soft removal, and retention cleanup review over destructive deletes. Hard deletion of retained task records, comments, attachments, notifications, audit rows, or export evidence is not allowed through normal operator routes and requires an approved administrative cleanup plan.

## Release Gate

Tasks release is blocked when retention windows, cleanup task ownership, hold behavior, or route impact are undocumented.

Retention policy changes must be reviewed before deploy when they touch task records, task comments, activity events, exports, audit rows, cleanup behavior, hold behavior, or related STLoads reconciliation evidence.
