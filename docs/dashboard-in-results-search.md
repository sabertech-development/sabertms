# Dashboard In-Results Search

Task 81 adds browser-local Dashboard in-results search.

## Scope

- Browser route: `/dashboard?q={term}` with existing Dashboard filter parameters
- Changed browser behavior: local filtering across already-loaded and already-permitted Dashboard loads, exceptions, and tasks
- Changed API fetch behavior: `GET /api/dashboard` no longer receives browser `q` for the normal Dashboard data refresh path
- Existing export routes keep their current query contract: `GET /api/dashboard/export` and `POST /api/dashboard/export/review`

## Contract

The Dashboard search box writes `q` into the browser URL, preserves active filters and role-mode state, and resets load pagination cursor when the search changes. The browser applies `q` only to rows already returned to the current user. It does not issue a broad hidden Dashboard search or request rows outside the current permitted data set.

Loads are matched against load number, customer, carrier, owner, origin city, destination city, status, load board state, document readiness, accounting readiness, tracking readiness, and message or LTL order labels. Exceptions are matched against exception type, severity, status, source record, owner, and source label. Tasks are matched against title, status, owner, source record, due label, and SLA label.

Keyboard selection and inspector selection reconcile against the visible in-results set, so selected rows remain selected when still visible and are cleared when no longer present. Empty search results show a route-safe plain-English empty state.

## API Ledger

No new backend API route, migration, STLoads mutation, IBM deployment route, build step, commit, deploy, or git push is added by this task. The changed browser route is `/dashboard?q={term}`. Existing export APIs preserve `q` in export/review URLs so exports continue to match the operator-visible filter contract.
