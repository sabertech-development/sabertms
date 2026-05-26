# Tasks Task Dependency Labels

## Scope

Tasks task dependency labels keep production work ordered so backend prerequisites, API prerequisites, migration prerequisites, UI tasks, related entity route prerequisites, route documentation prerequisites, and production signoff do not move ahead of required foundations.

Dependency labels do not change runtime behavior. They define the order used to complete Tasks work without letting UI surfaces, route mutations, inspector workflows, imports, exports, or release controls outrun their backend, database, related-route, documentation, and verification requirements.

## Dependency Map

1. `depends on: task route contracts`
   - Applies to UI tasks, inspector tasks, export tasks, import validation tasks, route tests, comments, activity, and workflow actions that read or mutate Tasks data.
   - Confirms `GET /api/tasks`, `POST /api/tasks`, `GET /api/tasks/:id`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/comments`, `POST /api/tasks/:id/comments`, and `GET /api/tasks/:id/activity` are implemented, tested, and documented before UI work is marked production ready.

2. `depends on: task migrations`
   - Applies before route use when a task reads or writes schema-backed state, indexes, comments, activity, audit events, idempotency records, ownership fields, source records, retention state, or import/export metadata.
   - Confirms migrations, rollback notes, risk labels, query-plan expectations, and tenant isolation evidence exist before the running application depends on the schema.

3. `depends on: related entity routes`
   - Applies before inspector workflows, links, related record navigation, source-record display, STLoads-origin follow-up work, document references, invoice references, customer/carrier references, and load references are treated as production ready.
   - Confirms related entity route prerequisites are documented and permission-gated before Tasks UI links, hydrates, or references those routes.

4. `depends on: route documentation`
   - Applies before production signoff for any task that adds, changes, consumes, or relies on a Tasks route, dashboard compatibility route, export route, import validation route, or related entity route.
   - Confirms affected routes are recorded in `apiroutes.md`, route impact is explicit, and no endpoint is hidden inside UI-only work.

5. `depends on: owner labels`
   - Applies before release phasing, risk review, blocker review, manual QA, and production signoff.
   - Confirms each task has one accountable owner and supporting reviewers before completion evidence is accepted.

6. `depends on: risk labels`
   - Applies before blocker review and final signoff.
   - Confirms security, migration, performance, external dependency, production deploy, compliance, and data quality risks are visible before the release decision.

7. `depends on: production blockers`
   - Applies before production signoff.
   - Confirms failed tests, missing route docs, broken auth, weak CSRF, cross-company leaks, unsafe migrations, unbounded list/export/import behavior, failed smoke checks, unresolved risk, or missing rollback evidence cannot be bypassed.

## Route Impact

Dependency labels add no backend route. They govern ordering and verification for the Tasks browser workflow and existing route families:

```text
/tasks
GET /api/auth/session
GET /api/dashboard/tasks
GET /api/tasks
POST /api/tasks
GET /api/tasks/:id
PATCH /api/tasks/:id
GET /api/tasks/:id/comments
POST /api/tasks/:id/comments
GET /api/tasks/:id/activity
GET /api/dashboard/export?section=tasks
POST /api/tasks/import/validate
POST /api/dashboard/actions/create-task
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
POST /api/dashboard/bulk
```

Related entity route prerequisites include documented and permissioned routes for loads, STLoads-origin records, documents, invoices, customers, carriers, messages, and any future task-linked operational record before the Tasks inspector treats those links as production ready.

## Validation

Before production signoff, verify that Tasks work follows the dependency map. UI tasks must not be treated as production ready until the backend prerequisites and API prerequisites they read or mutate are implemented, documented, and covered. Route work must not be treated as production ready until migration prerequisites and route documentation prerequisites are complete. Inspector workflows must not be treated as production ready until related entity route prerequisites are verified.

STLoads remains the loadboard of record. Tasks dependency labels may order Saber TMS work that references STLoads-origin follow-up tasks, but they must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
