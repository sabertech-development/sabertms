# EDI Transport Monitoring

VAN, SFTP, and API transport monitoring tracks EDI channel health separately from business message processing. STLoads remains the loadboard of record.

## Channel Scope

Saber TMS monitors VAN mailbox, SFTP, AS2, API, webhook, and other configured EDI transport channels separately from business message processing.

Transport health answers whether messages can move. Business processing answers whether moved messages are valid, accepted, rejected, acknowledged, or linked to a tender.

## Failure Tracking

Transport monitoring must track connection failures, authentication failures, mailbox backlog, file pickup delays, API failures, and transport retry queues.

Each failure record must include company, trading partner, channel, endpoint or mailbox alias, failure class, retry state, first seen time, last seen time, retry count, affected message count, affected tender count, route context, and redacted diagnostic summary.

## Partner And Tender Linkage

Transport failures must link to affected partners and tenders when the affected messages can be identified. Unknown-message failures remain partner-level until payload pickup or message parsing provides tender identity.

Affected tenders must show transport blockage in event history without changing tender status unless an authorized business workflow records a separate event.

## Alerts

Alert when transport health exceeds failure thresholds. Required thresholds include connection failure rate, authentication failure count, mailbox backlog age, mailbox backlog volume, file pickup delay, API failure rate, webhook failure rate, and transport retry queue age.

Alerts must name the partner, channel, severity, threshold, current value, first affected route, owner, and recommended response. Alerts must not expose credentials, raw payloads, tokens, mailbox passwords, API keys, or customer-sensitive tender data.

## Route Ownership

Transport monitoring is surfaced through existing EDI tender health and event routes:

- `GET /api/loadboard/loads/tenders/partners/health`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`

These routes surface transport health, affected partners and tenders, retry state, and alert evidence. They do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
