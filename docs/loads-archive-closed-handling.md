# Loads Archive And Closed Handling

Closed, cancelled, and archived loads remain searchable without staying in the default dispatcher workflow.

Routes:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/archived`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`

Archive scopes:

- `active`: excludes `closed`, `cancelled`, and `archived`.
- `archived`: returns only `closed`, `cancelled`, and `archived`.
- `all`: returns both active and archived records.

Default behavior:

- `GET /api/loadboard/loads` defaults to `active` when no closed status or search query is supplied.
- `GET /api/loadboard/loads/archived` forces `archive_scope=archived`.
- `GET /api/loadboard/loads?status=closed` searches closed loads.
- `GET /api/loadboard/loads?q={query}` searches active and archived loads so closed records remain findable by load number, customer, carrier, reference, and STLoads state.
- `GET /api/loadboard/loads/export` uses the same archive-scope behavior as the list route.

Retention and audit:

- Archived loads are not deleted by the list/archive behavior.
- Load detail, events, documents, accounting, tracking, and STLoads history remain available through existing company-scoped routes.
- `load_events` remains the load audit source of truth for closed and archived records.
- Retention cleanup must be handled by a separately reviewed retention job and must respect legal hold, claim, billing, STLoads reconciliation, and regulatory retention requirements.
