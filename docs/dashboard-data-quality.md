# Dashboard Data Quality Checks

## Scope

Dashboard data quality checks run as part of admin health. They detect broken operational references, invalid statuses, and missing company ids without exposing those failures to non-admin dashboard users.

These checks are admin health only. Non-admin dashboard responses continue to hide Operational Health and never receive data quality failure detail.

## Checks

Orphaned load references:

- invoices pointing at missing loads
- load activity rows pointing at missing loads

Orphaned task references:

- tasks whose `entity_type` is `load` and whose `entity_id` no longer resolves to a load

Orphaned exception references:

- tasks whose `entity_type` is `exception` and whose `entity_id` no longer resolves to a source task

Orphaned document references:

- documents whose `entity_type` is `load` and whose `entity_id` no longer resolves to a load

Orphaned activity references:

- load event activity rows whose load id no longer resolves to a load

Invalid statuses:

- load statuses outside the dashboard load lifecycle
- task statuses outside the dashboard task lifecycle
- document statuses outside accepted document states
- message statuses outside accepted message states
- invoice statuses outside accepted accounting states

Missing company ids:

- tenant-owned dashboard source tables with blank or null `company_name`
- affected tables include loads, customers, carriers, locations, contacts, documents, messages, invoices, and tasks

## Admin Health Surface

Data quality failures surface only through `GET /api/dashboard/health`, the Operational Health section, and admin-visible `GET /api/dashboard` health rows.

Providers:

- `data-quality-loads` reports `orphaned_load_references`
- `data-quality-tasks` reports `orphaned_task_references`
- `data-quality-exceptions` reports `orphaned_exception_references`
- `data-quality-documents` reports `orphaned_document_references`
- `data-quality-activity` reports `orphaned_activity_references`
- `data-quality-status` reports `invalid_statuses`
- `data-quality-company` reports `missing_company_ids`

Provider state is `online` when the count is zero and `degraded` when the count is greater than zero. Failure reasons use the stable format `{code}:{count}`.

## Route Coverage

Data quality checks affect these dashboard route families:

- `GET /api/dashboard/health`
- `GET /api/dashboard`
- `POST /api/dashboard/refresh`

This document adds no backend route.

## Release Gate

Dashboard data quality checks are complete only when:

- orphaned load references are checked
- orphaned task references are checked
- orphaned exception references are checked
- orphaned document references are checked
- orphaned activity references are checked
- invalid statuses are checked
- missing company ids are checked
- failures surface in admin health only
- route documentation records the affected route families
