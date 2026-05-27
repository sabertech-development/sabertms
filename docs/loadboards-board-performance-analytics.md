# Load Boards Board Performance Analytics

Document: `docs/loadboards-board-performance-analytics.md`

Load Boards board performance analytics define backend-owned operating metrics for public board outcomes. Backend contract `load_board_board_performance_analytics(` owns the metric labels, event sources, units, and audit events.

This adds no backend route. Board performance analytics use existing Load Boards read models and provider health evidence.

## Route Surface

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`

## Metrics

| Metric | Source | Unit |
| --- | --- | --- |
| lane performance | lane posting and booking rollups | quality score |
| time to cover | posted and booked events | minutes |
| failed post rate | handoff failure events | percent |
| repost rate | requeue and repost events | percent |
| withdrawal rate | withdrawn posting events | percent |
| booking quality | booking and exception outcomes | quality score |
| provider response latency | provider request timings | milliseconds |

Audit events are `loadboard_board_performance_rollup_started`, `loadboard_board_performance_rollup_refreshed`, and `loadboard_board_performance_rollup_failed`.

The browser must render only backend-provided board performance analytics. It must not synthesize lane performance, time to cover, failed post rate, repost rate, withdrawal rate, booking quality, or provider response latency from placeholder rows.

STLoads remains the load board of record. Saber TMS owns local board performance rollups, route documentation, and operator-safe labels.
