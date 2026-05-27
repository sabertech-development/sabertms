# Load Boards Carrier Engagement Analytics

Document: `docs/loadboards-carrier-engagement-analytics.md`

Load Boards carrier engagement analytics define backend-owned metrics for carrier marketplace activity. Backend contract `load_board_carrier_engagement_analytics(` owns the metric labels, event sources, units, and audit events.

This adds no backend route. Engagement analytics use existing and planned Load Boards read models.

## Route Surface

- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`

## Metrics

| Metric | Source | Unit |
| --- | --- | --- |
| views | carrier view events | count |
| offers | carrier response events | count |
| messages | carrier message events | count |
| response time | carrier response events | minutes |
| accepted rate versus posted rate | posted rate and accepted offer | currency delta |
| rejected offers | carrier response events | count |
| expired offers | carrier response events | count |
| lane response quality | lane engagement rollup | quality score |

Audit events are `loadboard_carrier_engagement_view_recorded`, `loadboard_carrier_engagement_offer_recorded`, `loadboard_carrier_engagement_message_recorded`, and `loadboard_carrier_engagement_rollup_refreshed`.

The browser must render only backend-provided analytics. It must not synthesize views, offers, messages, response time, accepted rate versus posted rate, rejected offers, expired offers, or lane response quality from placeholder rows.

STLoads remains the load board of record. Saber TMS owns local engagement rollups, route documentation, and operator-safe labels.
