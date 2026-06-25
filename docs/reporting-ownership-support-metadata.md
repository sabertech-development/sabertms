# Reporting Ownership And Support Metadata

Task 35 adds ownership and support metadata to the finance reporting catalog.

## Routes

- Browser: `/reporting`
- API: `GET /api/finance/reports`
- API alias tracked for catalog contract: `GET /api/finance/reports/catalog`

## Catalog Metadata

Each report definition returns `support_metadata` with:

- `owner`
- `steward`
- `approver`
- `sla`
- `support_contact`
- `escalation_path`
- `deprecation_policy`
- `internal_support_notes`

Normal users receive `[restricted]` for `internal_support_notes`. Restricted/support-capable callers may receive safe internal handling guidance, but raw diagnostics, private notes, SQL, stack traces, provider payloads, credentials, tokens, cookies, and restricted finance values remain excluded.

## UI

The `/reporting` report metadata panel shows owner, steward, approver, SLA, support contact, escalation path, and deprecation policy. Catalog search includes owner and support contact text.

## Targeted Evidence

- `scripts/reporting-task35-ownership-support-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_35_ownership_support_metadata`
