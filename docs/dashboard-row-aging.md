# Dashboard Row Aging

Task 82 adds Dashboard row aging.

## Scope

- Browser route: `/dashboard?aging={open|unassigned|blocked|overdue|stale|waiting}`
- Changed browser behavior: Dashboard load, exception, and task rows compute safe aging labels from existing timestamps and owner/status state.
- Changed export routes: `GET /api/dashboard/export?section=loads`, `GET /api/dashboard/export?section=exceptions`, and `GET /api/dashboard/export?section=tasks` include `age_seconds` and `age_state`.
- Changed alert rule contract: `row_aging` is a supported Dashboard alert rule type targeting `/dashboard?aging=stale`.

## Contract

Row aging is computed from backend-owned timestamps already present in the Dashboard response. The browser uses timezone-safe RFC3339 parsing for `Z` and numeric offsets, then labels work as `open`, `unassigned`, `blocked`, `overdue`, `stale`, or `waiting`. Aging labels appear in compact row action cells and the inspector detail panel.

The `aging` URL filter is browser-local and applies to already-loaded, already-permitted Dashboard rows. It does not add a hidden broad backend search. `aging_asc` and `aging_desc` are supported local load-console sort tokens. Existing filter, role mode, selected row, pagination, export, alert, and permission behavior is preserved.

## API Ledger

No new backend route, database migration, STLoads mutation, IBM deployment route, build step, commit, deploy, or git push is added. Existing Dashboard export APIs add `age_seconds` and `age_state` columns for row-aging evidence. The route-doc key for this task is `dashboard_row_aging`.
