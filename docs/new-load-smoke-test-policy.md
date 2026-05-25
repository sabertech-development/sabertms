# New Load smoke test policy

This policy governs smoke testing for `/loads/new` and the local New Load creation workflow. It adds no backend route.

## Route Scope

Smoke route coverage:

- `GET /api/auth/session`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`

Template and tender intake smoke checks, when included in the release, use:

- `POST /api/loadboard/loads/templates/:template_id/create-load`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`

STLoads publication is not part of New Load smoke creation. Local create must not call `POST /api/loadboard/stloads/push?load_id={load_id}`.

## Safe Payload Rule

New Load smoke checks may use only approved test-company payloads. The test company must be isolated from production customers, carriers, rates, contacts, references, notes, and accounting data.

Required payload properties:

- The authenticated user belongs to the approved test company.
- Customer, origin, destination, references, and document requirements belong to the test company.
- Financial fields are omitted unless the smoke tester has `loads.accounting` and the test company explicitly permits financial smoke testing.
- Carrier fields are omitted unless the smoke tester has approval to use a test-company carrier record.
- Required headers include `x-sabertms-csrf: loads.v1` and `idempotency-key`.

Forbidden payload properties:

- No production dummy loads.
- No placeholder customers.
- No fake carriers.
- No fake rates.
- No production customer references.
- No production contact values.
- No restricted notes.
- No copied credentials, cookies, tokens, database URLs, API keys, or session values.

## Validation-First Smoke

Every create smoke check must run validation first through `POST /api/loadboard/loads/import/validate`. Validation success does not prove create success, but validation failure blocks the create smoke check until the payload or permissions are corrected.

Validation smoke evidence must record:

- smoke route
- tester role
- environment
- result
- machine-code blocker or warning values when present

credentials must not be recorded.
Credentials must not be recorded.

## Create Smoke

Create smoke through `POST /api/loadboard/loads` is allowed only when the release owner approves a test-company load record. The created load must be read back through `GET /api/loadboard/loads/:id`, and creation evidence must be verified through `GET /api/loadboard/loads/:id/events` and `search_audit_log`.

Create smoke evidence must record:

- smoke route
- tester role
- environment
- result
- created load id
- idempotency outcome
- audit outcome
- cleanup or archival outcome

credentials must not be recorded.
Credentials must not be recorded.

## Cleanup or Archival

Every smoke-created load requires cleanup or archival before release signoff. If deletion is not supported, archive the smoke-created load under the test company and mark it as smoke evidence according to the retention policy.

Cleanup or archival must verify:

- The created load id is known.
- The load belongs to the test company.
- No STLoads publication occurred from local New Load create.
- The load is removed from active operations or archived under the approved test-company process.
- Audit evidence remains sanitized.

## Release Blockers

New Load smoke testing blocks release when any of these conditions occur:

- Authentication fails or returns the wrong company.
- Validation route creates a load record.
- Create succeeds without required permission, CSRF, idempotency, or company scope.
- Create uses production customer, carrier, rate, contact, reference, or note data.
- Detail read fails after successful create.
- `search_audit_log` is missing or exposes restricted values.
- Cleanup or archival is not recorded for a smoke-created load.
- STLoads publication is triggered during local New Load create.

## Evidence Format

Record smoke evidence in release notes or the approved operations tracker with these fields only:

- smoke route
- tester role
- environment
- result
- created load id, when a create smoke check is approved
- cleanup or archival status
- rollback decision, when applicable

Do not record usernames with passwords, bearer tokens, cookies, CSRF values, database URLs, customer contact values, carrier contact values, rates, margins, financial values, restricted notes, or raw provider payloads.
