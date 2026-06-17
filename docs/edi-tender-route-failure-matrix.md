# EDI Tender Route Failure Matrix

EDI tender route failure matrix defines safe failure behavior for list, detail, intake, accept, reject, reprocess, acknowledgment, application advice, partner profiles, mapping versions, transport, diagnostics, bulk, export, and sandbox routes.

STLoads remains the loadboard of record. Failure handling must never publish, withdraw, close, requeue, book, or mutate STLoads board records.

## Required States

Every route and browser workflow must have explicit loading, empty, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, parser failure, transport failure, server failure, unavailable, and stale-source states. The UI must show no blank screen and must disable unsafe actions when the current failure state makes mutation unsafe.

## Route Families

- List: `GET /api/loadboard/loads/tenders`
- Detail: `GET /api/loadboard/loads/tenders/:tender_id`
- Intake: `POST /api/loadboard/loads/tenders`
- Accept: `POST /api/loadboard/loads/tenders/:tender_id/accept`
- Reject: `POST /api/loadboard/loads/tenders/:tender_id/reject`
- Reprocess: `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- Acknowledgment: `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments` and `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- Application advice: 824 evidence on acknowledgment routes and events
- Partner profiles: `GET /api/loadboard/loads/tenders/partners/health`
- Mapping versions: parsed payload, events, and retry evidence
- Transport: partner health and retry evidence
- Diagnostics: raw payload, parsed payload, and event routes
- Bulk: `POST /api/loadboard/loads/tenders/bulk`
- Export: `GET /api/loadboard/loads/tenders/export`
- Sandbox: certification-mode views and guarded production-action denials

## Checks

Route-level checks cover retry behavior, disabled unsafe actions, permission denial, parser failure, transport failure, stale evidence, and no blank screen. Error copy must not expose credentials, raw payload bodies, SQL text, stack traces, provider secrets, cross-company identifiers, or raw API labels.

