# Load Boards route documentation index

Document: `docs/loadboards-route-documentation-index.md`

This index keeps the production Load Boards route documentation tied to the current STLoads-facing workflow. STLoads remains the load board of record, and Saber TMS route work must document the local API surface before any operator workflow is treated as production ready.

This adds no backend route. It indexes implemented and planned Load Boards route documentation so feature work can be checked without reading every workflow document.

## Covered Topics

| Topic | Route documentation source | Primary route surface |
| --- | --- | --- |
| carrier responses | `docs/loadboards-carrier-response-workflow.md` | `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/events` |
| posting rules | `docs/loadboards-posting-rules.md` | `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}` |
| rate visibility policy | `docs/loadboards-posting-rules.md` | `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/handoffs` |
| carrier safety | `docs/loadboards-carrier-safety.md` | `GET /api/loadboard/stloads/handoffs/:id`, planned carrier response routes |
| lifecycle SLA | `docs/loadboards-lifecycle-sla.md` | `GET /api/loadboard/stloads/handoffs`, `GET /api/loadboard/stloads/errors`, `GET /api/loadboard/stloads/events` |
| message handoff | `docs/loadboards-message-handoffs.md` | `GET /api/loadboard/stloads/handoffs/:id` |
| duplicate prevention | `docs/loadboards-posting-rules.md`, `docs/loadboards-duplicate-detection.md` | `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}` |
| emergency stop | `docs/loadboards-emergency-stop.md` | `GET /api/loadboard/stloads/health`, `GET /api/loadboard/stloads/emergency-stop/audit` |
| backfill/import | `docs/loadboards-backfill-import.md`, `docs/loadboards-backfill-import-validation.md` | `POST /api/loadboard/stloads/backfill/import`, `POST /api/loadboard/stloads/backfill/import/validate` |
| retention | `docs/loadboards-retention-policy.md`, `docs/loadboards-retention-controls.md` | existing read, webhook, retry, resolve, dismiss, and lifecycle handoff routes |
| support diagnostics | `docs/loadboards-support-diagnostics.md` | `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export` |

## Required Route Family

The route documentation set must continue to cover these Load Boards routes:

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/emergency-stop/audit`
- `POST /api/loadboard/stloads/backfill/import`
- `POST /api/loadboard/stloads/backfill/import/validate`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`

Every listed topic must keep plain-English operator behavior, company scope, permission checks, audit evidence, rate limits where applicable, redaction for restricted fields, and a clear statement that Saber TMS does not directly write STLoads database tables.
