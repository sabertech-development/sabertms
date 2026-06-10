# Carrier API Subscriptions

## Scope

Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates. This subscription profile is represented in the frontend by `CarrierApiSubscription`, governed by `CarrierApiSubscriptionPolicy`, surfaced through `carrier_api_subscription_rows`, and checked by `scripts/carriers-api-subscriptions-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_api_subscription_store` | Store endpoint, event types, status, owner, and last delivery state through `subscription_key`, `endpoint`, `event_types`, `status`, `owner`, `last_delivery_state`, `secret_reference`, `secret_redacted`, and `audit_state`. | `carrier_api_subscription_update_failed` | `carrier_api_subscription_update` |
| `carrier_api_subscription_event_coverage` | Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates. | `carrier_api_subscription_event_type_invalid` | `carrier_api_subscription_event_matched` |
| `carrier_api_subscription_secret_redaction` | Redact subscription secrets and expose only approved secret references or redaction state. | `carrier_api_subscription_secret_forbidden` | `carrier_api_subscription_secret_redacted` |
| `carrier_api_subscription_delivery_state` | Track last delivery state without replaying external side effects from browser reads. | `carrier_api_subscription_delivery_state_invalid` | `carrier_api_subscription_delivery_state_recorded` |
| `carrier_api_subscription_audit` | Audit subscription changes, event matching, delivery state changes, redaction decisions, and failures. | `carrier_api_subscription_audit_failed` | `carrier_api_subscription_audit` |

## Event Coverage

Supported event types are onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates. Unsupported event types must fail with `carrier_api_subscription_event_type_invalid` before subscription state is accepted or shown as active.

## Secret Redaction

`carrier_api_subscription_secret_display` never exposes token, bearer, API key, shared secret, webhook secret, credential, or authorization values. Subscriptions with redacted credentials render `Secret redacted`; subscriptions with an approved stored reference render `Secret reference stored`; subscriptions without credential evidence render `No secret reference`.

## Inspector Behavior

The API Subscriptions inspector section reads `CarrierApiSubscription` rows from the carrier detail envelope. Empty subscriptions render `No carrier API subscriptions`; present rows show endpoint, event types, status, owner, last delivery state, secret redaction state, and audit state.

## Audit Requirements

Audit subscription changes through `carrier_api_subscription_update`, `carrier_api_subscription_event_matched`, `carrier_api_subscription_secret_redacted`, `carrier_api_subscription_delivery_state_recorded`, and `carrier_api_subscription_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, subscription key, endpoint, event types, status, owner, last delivery state, secret reference, redaction state, changed fields, and stable errors without storing credentials, tokens, raw provider payloads, SQL, stack traces, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-api-subscriptions-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
