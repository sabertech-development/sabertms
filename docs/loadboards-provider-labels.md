# Load Boards Provider Labels

## Provider abstraction labels

The Load Boards tab exposes provider abstraction labels so STLoads can remain the only active provider today without forcing future board providers into STLoads-only UI wording.

Current active provider:

| Field | Label | Current value |
| --- | --- | --- |
| `board_provider` | Board provider | STLoads |
| `provider_record_id` | Provider record | STLoads record id when available |
| `provider_status` | Provider status | Normalized STLoads status |
| `provider_route_target` | Provider route | Saber route to the provider record detail |
| `provider_health` | Provider health | STLoads health state |
| `active_provider` | Active provider | STLoads |
| `active_provider_key` | Active provider key | stloads |

STLoads is the only active provider. Operator-facing screens must render operator-safe labels from the provider label contract and must not hard-code STLoads-only labels outside the active provider display name. Future board providers must supply the same label contract before being enabled.

Routes carrying these labels:

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
