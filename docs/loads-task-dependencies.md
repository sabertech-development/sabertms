# Loads Task Dependency Labels

## Scope

Loads task dependency labels keep production work ordered so API prerequisites, migration prerequisites, UI tasks, STLoads contract prerequisites, route documentation prerequisites, and production signoff do not move ahead of required foundations.

Dependency labels do not change runtime behavior. They define the order used to complete Loads work without letting UI surfaces, route mutations, or release controls outrun their backend, database, documentation, and verification requirements.

## Dependency Map

1. `depends on: loadboard route contracts`
   - Applies to UI tasks, inspector tasks, export tasks, route tests, and workflow actions that read or mutate Loads data.
   - Confirms `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, and related route contracts are documented before UI work is marked production ready.

2. `depends on: loads migrations`
   - Applies before route use when a task reads or writes schema-backed state, indexes, feature flags, requirements, tenders, templates, exceptions, appointments, documents, audit events, or idempotency records.
   - Confirms migrations, rollback notes, risk labels, and tenant isolation evidence exist before the running application depends on the schema.

3. `depends on: STLoads contract tests`
   - Applies before handoff workflows, retry behavior, webhook reconciliation, STLoads search, and external loadboard state are treated as production ready.
   - Confirms `POST /api/loadboard/stloads/push?load_id={load_id}` and related STLoads response/webhook contracts have stable request, response, error, retry, and duplicate-side-effect behavior.

4. `depends on: route documentation`
   - Applies before production signoff for any task that adds, changes, consumes, or relies on a Loads route.
   - Confirms affected routes are recorded in `apiroutes.md`, route impact is explicit, and no new endpoint is hidden inside UI-only work.

5. `depends on: owner labels`
   - Applies before release phasing, risk review, blocker review, manual QA, and production signoff.
   - Confirms each task has one accountable owner and supporting reviewers before completion evidence is accepted.

6. `depends on: risk labels`
   - Applies before blocker review and final signoff.
   - Confirms security, migration, performance, external dependency, production deploy, compliance, and data quality risks are visible before the release decision.

7. `depends on: production blockers`
   - Applies before production signoff.
   - Confirms failed tests, missing route docs, broken auth, cross-company leaks, unsafe migrations, failed STLoads sync, failed smoke checks, or unresolved risk cannot be bypassed.

## Route Impact

Dependency labels add no backend route. They govern ordering and verification for existing and planned Loads route families:

```text
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/notes
GET /api/loadboard/loads/:id/documents
GET /api/loadboard/loads/export
GET /api/loadboard/search
POST /api/loadboard/stloads/push?load_id={load_id}
```

## Validation

Before production signoff, verify that Loads work follows the dependency map. UI tasks must not be treated as production ready until the API prerequisites they read or mutate are implemented, documented, and covered. Route work must not be treated as production ready until migration prerequisites and route documentation prerequisites are complete. STLoads handoff workflows must not be treated as production ready until STLoads contract prerequisites are verified.
