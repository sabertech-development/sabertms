# EDI Sanitized Test Fixture Library

The sanitized EDI test fixture library stores sanitized partner payload samples for parser, validator, replay, and contract tests. STLoads remains the loadboard of record.

## Message Type Coverage

The fixture library must include sanitized partner payload samples for 204, 990, 997, 999, 824, and other supported message types.

Required fixture categories include accepted, rejected, malformed, duplicate, partner-specific, and edge-case fixtures. Partner-specific fixtures must identify the partner profile version without exposing partner secrets.

## Redaction Rules

Prevent real credentials, customer secrets, driver data, financial secrets, and restricted payloads from entering fixtures.

Fixtures must redact API keys, mailbox passwords, tokens, customer account secrets, real customer contact details, driver personal data, rates not approved for test evidence, financial secrets, banking data, restricted notes, and raw payload identifiers that can trace back to a real customer or carrier.

Every fixture must include a redaction checklist, source classification, sanitizer version, reviewer, and approval date before it can be used in tests.

## Test Usage

Fixtures must be usable by parser tests, validator tests, replay tests, and contract tests. Parser tests verify message shape and segment handling. Validator tests verify partner profile rules. Replay tests verify reprocessing behavior without production side effects. Contract tests verify route documentation and stable response behavior.

Malformed, duplicate, partner-specific, and edge-case fixtures must cover unsupported message types, bad dates, invalid codes, duplicate control numbers, missing required segments, invalid loops, oversized payloads, and partner-specific invalid combinations.

## Route Ownership

Fixture library behavior is documented for routes that expose or replay EDI payload evidence:

- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`

These routes may be tested with sanitized fixtures only. Fixtures must not publish, withdraw, close, requeue, book, or mutate STLoads board records.
