# Loads Command And Event Boundaries

Loads mutations treat incoming requests as commands and persisted load events as recorded facts.

Commands:

- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- Load-owned mutation routes under `/api/loadboard/loads/:id/*`

Command requirements:

- Authenticated company scope.
- Loads permission policy.
- `x-sabertms-csrf: loads.v1` on browser-origin mutations.
- Idempotency where retryable.
- Current-update conflict checks where the command changes an existing load.
- Rate-limit bucket assignment.

Events:

- Persisted rows in `load_events`.
- Search audit records written for mutation visibility.
- STLoads webhook status events received from the load board of record.

Event requirements:

- Events are recorded facts, not UI state.
- Event payloads include `command.kind=mutation_request`.
- Event payloads include `event.kind=recorded_fact`.
- Event payloads identify `event.source_of_truth=backend`.
- Event payloads preserve redacted `before` and `after` facts.
- UI-only route state such as selected row, inspector state, saved view, density, column state, drawer state, active tab, and scroll position is stripped before persistence.

Source of truth:

- PostgreSQL load records and `load_events` are the Saber TMS source of truth for broker workflow.
- STLoads remains the source of truth for published load board marketplace state.
- Leptos route/query state controls operator view state only and must not be persisted as load fact data.
