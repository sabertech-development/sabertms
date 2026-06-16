# Tasks print and PDF summary

Task summaries are generated from the task-owned detail read model for shift handoff, supervisor review, customer issue review, and internal operations review.

## Routes

- `GET /api/tasks/:id/print-summary` returns a print-ready JSON summary and requires task read permission.
- `GET /api/tasks/:id/pdf-summary` returns a PDF-ready JSON summary and requires task export permission.

Both routes are company scoped, rate limited, source-record permission aware, and audit backed. The PDF-ready route is treated as an export and fails closed if export audit cannot be written.

## Summary contract

Each response includes:

- readable header fields for task title, status, priority, and task type
- task context for queue, owner, due state, and update time
- source record kind, state, and visible identifier when permitted
- checklist status with due dates and evidence requirements
- comments allowed for the internal operations audience
- attachment names with kind, content type, document state, and download safety
- audit references limited to event type and timestamp
- explicit `empty_sections` entries for missing checklist, comments, attachments, or audit references
- `print_route` and `pdf_route` references for client handoff

## Redaction

The formatter redacts sensitive internal, financial, credential, personal, customer, carrier, audit, and cross-company strings before they enter printable fields. Restricted source records hide identifiers, redacted comments are omitted, and restricted comments require export/admin authority.

## Audit

`task_print_summary_read` and `task_pdf_summary_export` audit events record the task id, format, audience, route, source state, redaction state, empty sections, and section counts. Audit payloads intentionally omit task titles, comment bodies, attachment names, and raw source data.
