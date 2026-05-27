# EDI tender post-deploy monitoring checklist

EDI tender post-deploy monitoring checklist defines the first production observation window after an EDI / Tenders release. It adds no runtime route and observes existing tender, payload, export, response, partner, task, load, and session routes.

STLoads remains the loadboard of record. Monitoring may report STLoads handoff pressure or partner integration health, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Signals To Monitor

| Signal | Evidence | Owner |
| --- | --- | --- |
| tender route error rates | HTTP 4xx/5xx rate, route error logs, panic logs, failed browser fetches for `/edi` and EDI tender API routes | backend owner |
| query latency | `edi_tenders_query_latency_ms`, p95, p99, database slow query logs, Code Engine CPU and memory | database owner |
| mutation failures | failed accept, reject, hold, owner, pricing review, capacity review, duplicate resolution, validation resolution, create-load, and response retry commands | backend owner |
| inbound failures | failed inbound 204 tender parsing, invalid partner profile, mailbox/API/VAN ingest failure, duplicate inbound suppression | integration owner |
| outbound response failures | failed 990 accept/reject responses, transport failures, retry exhaustion, response payload build failures | integration owner |
| deadline misses | tenders crossing response deadline, due-soon queue growth, SLA breaches, unresolved expired tenders | operations owner |
| validation failures | validation error count, unresolved blocking validation rows, correction failures, invalid segment patterns | operations owner |
| duplicate spikes | duplicate tender count, duplicate control number spikes, duplicate load-creation guard hits | operations owner |
| dead-letter backlog | open dead-letter records, replay queue age, failed replay count, dead-letter age by partner | integration owner |
| partner acknowledgment delays | 997/999 acknowledgment lag, missing acknowledgment count, rejected acknowledgment count | integration owner |
| replay failures | `edi_tenders_replay_failures_total`, replay denial, replay idempotency conflict, replay partner rejection | backend owner |
| export failures | export timeout, export audit failure, export redaction failure, restricted-field leak check | compliance owner |

## first-hour review window

Run the first-hour review window immediately after deployment and again at the end of the first hour:

- Confirm `/edi`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, and `GET /api/loadboard/loads/tenders/export` are available for authenticated users.
- Confirm unauthenticated users cannot read tender rows, payloads, exports, partner health, or mutation results.
- Confirm tender route error rates stay below the release threshold and no panic, stack trace, SQL error, credential, token, or raw provider payload appears in logs.
- Confirm query latency stays inside the approved p95 and p99 performance targets.
- Confirm mutation failures are not elevated for accept, reject, hold, owner, pricing review, capacity review, duplicate resolution, validation resolution, create-load, or response retry routes.
- Confirm inbound failures, outbound response failures, deadline misses, validation failures, duplicate spikes, dead-letter backlog, partner acknowledgment delays, replay failures, and export failures have named owners when nonzero.
- Confirm `POST /api/loadboard/loads/tenders/:tender_id/accept` and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` still require CSRF, idempotency, permission, company scope, partner scope, and concurrency evidence.
- Record post-deploy findings in release documentation before the first-hour review closes.

## first-day review window

Run the first-day review window at the end of the first business day after deployment:

- Compare tender route error rates, query latency, mutation failures, inbound failures, outbound response failures, deadline misses, validation failures, duplicate spikes, dead-letter backlog, partner acknowledgment delays, replay failures, and export failures against the first-hour results and pre-release baselines.
- Confirm no demo tenders, placeholder payloads, fake rates, fake partner records, cross-company rows, cross-partner rows, or unredacted restricted fields appeared in production.
- Confirm operations reviewed unresolved expired tenders, validation failures, duplicate conflicts, failed responses, and dead-letter backlog.
- Confirm compliance reviewed export failures, redaction evidence, restricted-field exclusions, and audit rows.
- Confirm integration owners reviewed partner acknowledgment delays, inbound failures, outbound response failures, replay failures, and partner transport health.
- Confirm all critical findings have remediation owners and due dates.
- Record post-deploy findings, accepted risks, follow-up owners, and due dates in release documentation.

## owners for monitoring response

- backend owner: tender route error rates, mutation failures, response retry failures, idempotency, CSRF, permission gates, and panic logs
- database owner: query latency, index usage, locks, slow queries, table growth, and export query pressure
- integration owner: inbound failures, outbound response failures, partner acknowledgment delays, replay failures, partner profiles, and dead-letter backlog
- operations owner: deadline misses, validation failures, duplicate spikes, due-soon queues, owner assignment, and unresolved operator work
- compliance owner: export failures, redaction evidence, restricted-field exclusions, payload access, and audit evidence
- release owner: first-hour review window, first-day review window, post-deploy findings, go/no-go follow-up, and release documentation

## Release Documentation

Record post-deploy findings in release documentation with:

- route or signal
- owner
- severity
- first observed time
- affected company or partner
- user-facing impact
- mitigation
- follow-up task
- due date
- final status
