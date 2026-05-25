# Loads Migration Risk Classification

Loads migration risk classification is required before production deploy. Every Loads migration must name its risk, route impact, tenant isolation risk, data-loss risk, rollback or forward-fix path, and extra verification requirement.

## Risk Scale

Low risk migrations add isolated indexes or additive structures that do not change required route behavior.

Medium risk migrations add route-facing tables, constraints, feature configuration, or write paths that require app and database compatibility during deploy.

High risk migrations rewrite existing tenant data, remove data, narrow existing constraints, or require a carefully staged rollback. No high risk migration can deploy without explicit extra verification.

## Category Rules

Blocking migration means the application revision cannot safely use the related route until the migration exists.

Destructive migration means the migration drops, truncates, rewrites, or narrows existing production data.

Backfill migration means the migration updates existing rows or derives new values from existing data.

Tenant isolation risk means the migration can expose or mix company-scoped records if keys, indexes, or constraints are wrong.

Data-loss risk means rollback or failed deploy can remove, orphan, or make production load workflow data unavailable.

Rollback or forward-fix path must be known before the migration is treated as production ready.

Extra verification is required for every high risk migration and for any medium risk migration that affects load creation, STLoads handoff, accounting visibility, or document workflow.

## Migration Classifications

### 0024_loads_query_indexes.sql

Risk: low risk.

Blocking migration: no.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: low; indexes must keep company-scoped query plans on `loads.company_name` and related load-owned tables.

Data-loss risk: low; indexes do not remove data.

Affected routes:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`

Rollback or forward-fix path: drop only the added indexes if write latency or query plans regress. Prefer forward-fixing index definitions when rollback would remove needed read performance. Extra verification: run `docs/loads-query-plans.md` checks before production signoff.

### 0025_load_requirement_configs.sql

Risk: medium risk.

Blocking migration: yes for company-owned configurable load requirements.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; requirement configs must remain scoped by company.

Data-loss risk: low; deleting the table removes requirement configuration, not load records.

Affected routes:

- `GET /api/loadboard/loads/requirements`
- `PUT /api/loadboard/loads/requirements`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`

Rollback or forward-fix path: deploy an application revision that no longer reads or writes requirement configs, then run `docs/migration-rollbacks/0025_load_requirement_configs.sql`. Extra verification: verify default requirement behavior and tenant isolation after rollback.

### 0026_load_feature_flags.sql

Risk: medium risk.

Blocking migration: yes for persisted Loads feature flags.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; flags must be company-scoped and cannot leak risky workflows between companies.

Data-loss risk: low; rollback disables persisted feature switches but does not delete load records.

Affected routes:

- `GET /api/loadboard/loads/feature-flags`
- `PUT /api/loadboard/loads/feature-flags`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

Rollback or forward-fix path: deploy an application revision that uses safe default feature states, then run `docs/migration-rollbacks/0026_load_feature_flags.sql`. Extra verification: confirm risky flags default off and STLoads bulk actions remain gated.

### 0028_load_duplicate_detection.sql

Risk: high risk.

Blocking migration: yes for company-scoped load creation and import validation.

Destructive migration: no, but it changes uniqueness enforcement.

Backfill migration: no.

Tenant isolation risk: high; the migration replaces global load-number uniqueness with company-scoped uniqueness and must not allow cross-company leaks or same-company duplicates.

Data-loss risk: medium; an unsafe rollback could reject valid cross-company duplicate load numbers or block load creation.

Affected routes:

- `POST /api/loadboard/loads`
- `POST /api/loadboard/loads/import/validate`
- `GET /api/loadboard/loads`

Rollback or forward-fix path: deploy an application revision compatible with the legacy uniqueness rule before running `docs/migration-rollbacks/0028_load_duplicate_detection.sql`; prefer forward-fixing duplicate checks if production data already contains legitimate cross-company duplicate load numbers. Extra verification: create same load number in two separate companies, reject duplicate within one company, and verify no cross-company data appears in search or list routes.

### 0029_customer_tenders.sql

Risk: medium risk.

Blocking migration: yes for customer tender intake and accept/reject workflow.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; tenders must remain company-scoped through list, accept, reject, and created-load events.

Data-loss risk: medium; rollback can remove pending tender records if the table is dropped.

Affected routes:

- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads`

Rollback or forward-fix path: stop tender writes, export or preserve pending tender records when required, deploy a revision without tender routes, then run `docs/migration-rollbacks/0029_customer_tenders.sql`. Extra verification: accept one company-scoped tender into a load and reject cross-company access.

### 0030_load_templates.sql

Risk: medium risk.

Blocking migration: yes for reusable load templates and recurrences.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; templates and recurrences must be company-scoped.

Data-loss risk: medium; rollback can remove saved customer lane patterns and recurrence configuration.

Affected routes:

- `GET /api/loadboard/loads/templates`
- `POST /api/loadboard/loads/templates`
- `POST /api/loadboard/loads/templates/:template_id/create-load`
- `POST /api/loadboard/loads/templates/:template_id/recurrences`
- `POST /api/loadboard/loads`

Rollback or forward-fix path: stop template writes, preserve required template definitions outside the rollback, deploy a revision without template routes, then run `docs/migration-rollbacks/0030_load_templates.sql`. Extra verification: verify template-created loads remain valid after rollback and no recurrence job writes to removed tables.

### 0031_load_exceptions.sql

Risk: medium risk.

Blocking migration: yes for load exception workflow.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; exceptions must remain scoped by company and load id.

Data-loss risk: medium; rollback can remove open exception workflow state.

Affected routes:

- `GET /api/loadboard/loads/:id/exceptions`
- `POST /api/loadboard/loads/:id/exceptions`
- `POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate`
- `GET /api/loadboard/loads`

Rollback or forward-fix path: stop exception writes, export open exception state when required, deploy a revision without exception routes, then run `docs/migration-rollbacks/0031_load_exceptions.sql`. Extra verification: verify open exception state in list/inspector and reject cross-company exception access.

### 0032_load_appointments.sql

Risk: medium risk.

Blocking migration: yes for appointment workflow.

Destructive migration: no.

Backfill migration: no.

Tenant isolation risk: medium; appointment records must remain scoped by company and load id.

Data-loss risk: medium; rollback can remove appointment request and confirmation state.

Affected routes:

- `GET /api/loadboard/loads/:id/appointments`
- `POST /api/loadboard/loads/:id/appointments`
- `POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm`
- `GET /api/loadboard/loads`

Rollback or forward-fix path: stop appointment writes, preserve active appointment windows where required, deploy a revision without appointment routes, then run `docs/migration-rollbacks/0032_load_appointments.sql`. Extra verification: verify requested and confirmed appointments survive deploy and cannot be read across company scope.

## Production Gate

Before production deploy, confirm that every Loads migration has:

- risk classification
- blocking migration status
- destructive migration status
- backfill migration status
- tenant isolation risk
- data-loss risk
- affected routes
- rollback or forward-fix path
- extra verification requirement
- local verification evidence

Any missing item is a release blocker.
