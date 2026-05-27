# Load Boards Location Visibility Options

Document: `docs/loadboards-location-visibility.md`

Load Boards location visibility options define how pickup and delivery locations may be shown before and after booking. Backend contract `load_board_location_visibility_options(` owns the supported display levels and audit events.

This adds no backend route. The options apply to existing Load Boards read models and outbound posting routes.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Visibility Options

| Option | Before booking | Exact address |
| --- | --- | --- |
| city/state only | allowed | no |
| city/state/zip | allowed | no |
| approximate pickup area | allowed | no |
| approximate delivery area | allowed | no |
| full address after booking | blocked | yes |

Audit events are `loadboard_location_visibility_applied`, `loadboard_location_visibility_restricted`, and `loadboard_location_visibility_released_after_booking`.

Full address after booking must remain blocked before booking unless another documented approval workflow permits address release. Public posting routes must apply location visibility before handoff intent is created.

STLoads remains the load board of record. Location visibility controls local Saber TMS disclosure and must not directly write STLoads database tables.
