# Reporting Versioning And Deprecation

Task 36 adds governed report versioning and deprecation metadata.

## Routes

- Browser: `/reporting`
- API: `GET /api/finance/reports`
- API alias tracked for catalog contract: `GET /api/finance/reports/catalog`
- API: `GET /api/finance/reports/:report_key/versions`

## Contract

Catalog responses include `version_metadata` with:

- `current_version`
- `replacement_report`
- `migration_notes`
- `compatibility_window`
- `deprecation_warning`
- `retirement_state`
- `breaking_change_control`

The versions route returns the current active version history with owner approval, route documentation, and historical run behavior markers.

## Historical Runs

Historical run behavior is preserved by immutable run snapshots: report key, filters, result snapshot, export formats, generated timestamps, freshness context, and redaction state remain attached to the run created at execution time.

## UI

The `/reporting` metadata panel shows current version, retirement state, replacement report, migration notes, compatibility window, and breaking-change control.

## Targeted Evidence

- `scripts/reporting-task36-versioning-deprecation-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_36_versioning_deprecation`
