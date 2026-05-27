# Load Boards Freshness Display Rules

Document: `docs/loadboards-freshness-display-rules.md`

Load Boards freshness display rules map the backend-owned freshness contract to concise operator UI states. This adds no backend route.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/loads/export`

## UI States

| Backend state | Operator label | Severity | CSS class |
| --- | --- | --- | --- |
| fresh | Current | normal | `loadboards-freshness-fresh` |
| stale | Refresh needed | medium | `loadboards-freshness-stale` |
| delayed | Delayed | medium | `loadboards-freshness-delayed` |
| out of sync | Review mismatch | high | `loadboards-freshness-out-of-sync` |
| failed | Failed | high | `loadboards-freshness-failed` |
| unknown | Unknown | medium | `loadboards-freshness-unknown` |
| provider unavailable | STLoads unavailable | critical | `loadboards-freshness-provider-unavailable` |

## Required Surfaces

- Overview metrics
- Handoff rows
- Inspector
- Webhook events
- Sync errors
- Health panels
- Exports

The browser may derive display state only from backend-owned timestamps, STLoads state, provider error state, webhook event data, and the health route response. It must not invent placeholder freshness values. Export labels must match the same operator label shown at read time.

STLoads remains the load board of record.
