# EDI Parser Fuzz And Negative Testing

EDI parser fuzz and negative testing verifies that unsafe, malformed, unsupported, oversized, and partner-invalid payloads fail closed. STLoads remains the loadboard of record.

## Failure Mode Coverage

Negative tests must cover malformed segments, missing loops, bad date formats, invalid codes, duplicate control numbers, oversized payloads, unsupported message types, and partner-specific invalid combinations.

Fuzz inputs must vary segment delimiters, element separators, control numbers, date and time formats, loop order, required segment presence, optional segment volume, message type identifiers, code values, partner profile values, and payload size.

Every critical parser failure mode must have regression coverage after it is discovered.

## Safe Failure Behavior

parser failures are safe when they fail closed, preserve company scope, preserve partner scope, do not create placeholder tenders, do not create production loads, do not send outbound responses, and do not mutate STLoads records.

Parser failures must be logged with redacted context, correlation id, route, company, partner, message type when known, failure class, and payload reference. Raw payload secrets must not be logged.

Failures must route to validation or dead-letter workflows depending on whether the payload can be tied to a partner and message type. Validation workflow is used for correctable partner/message issues. Dead-letter workflows are used for unparseable, unsupported, oversized, unsafe, or security-sensitive payloads.

## Security Gates

malformed payloads cannot bypass tenant, partner, or permission checks.

Tenant checks must run before any company-scoped data is exposed. Partner checks must run before partner-owned payload data is surfaced. Permission checks must run before raw payload, parsed payload, retry, validation resolution, or event detail access.

## Route Ownership

Parser fuzz and negative testing applies to payload and retry routes:

- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`

These routes must fail safely for malformed, unauthorized, wrong-partner, wrong-company, unsupported, oversized, and invalid payload cases. They do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
