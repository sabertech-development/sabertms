# Operations customer-safe degradation copy

This catalog owns approved language for Operations degradation states. It applies to UI error states, notifications, exports, customer-facing or carrier-facing status updates, incident status updates, and command-center degradation messages.

## Required states

| State | Operator copy intent | Customer-safe copy intent |
| --- | --- | --- |
| `provider_outage` | A connected service is unavailable; safe review continues and dependent actions pause. | Some Operations updates are delayed; freight records remain protected. |
| `stale_data` | Visible data may be out of date; refresh before dependent actions. | Some update times may lag while Operations refreshes current status. |
| `partial_failure` | Part of Operations is delayed; unaffected workflows remain available. | Some updates are delayed while other Operations work continues. |
| `retry_window` | Retry is paused until a safe window. | A delayed update is scheduled for the next safe retry window. |
| `degraded_module` | Safe manual work remains available while dependent actions pause. | One Operations area is delayed and records remain reviewable. |
| `recovered_service` | Refresh records before resuming paused actions. | Delayed Operations updates have recovered and records are refreshing. |

## Required surfaces

- `ui_error_states`
- `notifications`
- `exports`
- `incident_status_updates`
- `command_center_degradation`
- `post_deploy_smoke`

## Prohibited terms and details

Customer-safe degradation copy must not expose SQL, stack traces, credentials, tokens, raw provider payloads, private notes, contact details, precise coordinates, margin, cost data, secrets, database URLs, authorization headers, cookies, or internal audit payloads.

## Route contract

The active backend copy catalog is returned by `GET /api/operations/observability` in `customer_safe_degradation_copy`. Release is blocked when UI copy, notifications, exports, incident updates, customer portal payloads, or carrier portal payloads drift from that catalog or include prohibited terms.
