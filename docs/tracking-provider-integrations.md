# Tracking Provider Integrations

Tracking provider integrations are the production contracts for provider configuration, provider health, geofences, mobile/carrier intake, webhooks, outbound events, replay, source priority, duplicate suppression, out-of-sequence protection, and weather traffic and road-closure context.

STLoads remains the loadboard of record. Saber TMS owns company-scoped tracking operations, provider configuration, event intake, event normalization, audit evidence, customer-safe tracking updates, and operator recovery workflows.

This document covers production tracking provider work only. It must not be satisfied with demo providers, fake map points, placeholder ETA values, synthetic carrier events, or sample webhook payloads in production views.

## Route Contract Summary

All implemented Tracking routes are mounted under `/api/loadboard`, require an authenticated Saber TMS session, and require a non-empty company scope. Browser-origin mutations require `x-sabertms-csrf: loads.v1`, `idempotency-key`, and `expected_updated_at` unless a future service-to-service route explicitly documents a different contract.

| Status | Method | Route | Purpose |
| --- | --- | --- | --- |
| Implemented | GET | `/api/loadboard/loads/tracking` | Company-scoped tracking list and saved-view backing data. |
| Implemented | GET | `/api/loadboard/loads/:id/tracking` | Company-scoped tracking detail for a load. |
| Implemented | GET | `/api/loadboard/loads/:id/tracking/events` | Company-scoped tracking event history. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/events` | Generic audited tracking event write. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/check-calls` | Manual check-call event creation. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/eta` | ETA update with reason/source evidence. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/location` | Manual or permitted sourced location update. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/milestones` | Pickup, delivery, and route milestone update. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/exceptions` | Tracking exception creation. |
| Implemented | PATCH | `/api/loadboard/loads/:id/tracking/exceptions/:exception_id` | Controlled exception update. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve` | Exception resolution. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/gps/refresh` | Provider-backed GPS refresh request. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/gps/retry` | Failed GPS event/provider retry request. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/customer-updates` | Customer-safe tracking update logging/sending workflow. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/carrier-update-requests` | Carrier update request workflow. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry` | Failed integration retry request. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress` | Failed integration suppression request. |
| Implemented | GET | `/api/loadboard/loads/tracking/export` | Tracking-safe CSV export. |
| Implemented | GET | `/api/loadboard/loads/tracking/dashboard` | Tracking aggregate counts. |
| Implemented | GET | `/api/loadboard/loads/tracking/providers` | Provider configuration list without secrets. |
| Implemented | POST | `/api/loadboard/loads/tracking/providers` | Create provider configuration by company. |
| Implemented | PATCH | `/api/loadboard/loads/tracking/providers/:provider_id` | Update provider status, limits, mapping, and credentials reference. |
| Implemented | POST | `/api/loadboard/loads/tracking/providers/:provider_id/test` | Validate provider credentials and health without exposing secrets. |
| Implemented | GET | `/api/loadboard/loads/tracking/provider-health` | Provider health dashboard with status, backlog, and affected loads. |
| Implemented | GET/POST | `/api/loadboard/loads/tracking/geofences` | Facility geofence configuration. |
| Implemented | PATCH | `/api/loadboard/loads/tracking/geofences/:geofence_id` | Update geofence radius, coordinates, type, and active state. |
| Implemented | POST | `/api/loadboard/loads/:id/tracking/geofence-events` | Geofence enter/exit event intake and milestone linking. |
| Implemented | POST | `/api/loadboard/tracking/mobile/events` | Driver mobile tracking event intake. |
| Implemented | POST | `/api/loadboard/tracking/carrier-portal/events` | Carrier portal tracking event intake. |
| Implemented | POST | `/api/loadboard/tracking/webhooks/:provider_key` | External provider webhook intake with signature, company mapping, load reference, idempotency, and failed-event review evidence. |
| Implemented | GET | `/api/loadboard/tracking/outbox/events` | Outbound tracking event delivery history. |
| Implemented | POST | `/api/loadboard/tracking/outbox/events/:event_id/retry` | Retry outbound retry/dead-letter delivery records. |
| Implemented | POST | `/api/loadboard/tracking/replay-runs` | Start approved replay or backfill run. |
| Implemented | GET | `/api/loadboard/tracking/replay-runs/:run_id` | Replay/backfill status and audit evidence. |
| Planned | GET | `/api/loadboard/loads/:id/tracking/context` | Weather, traffic, and road-closure context. |

Planned routes must not be shown as available in operator UI until route code, company-scope tests, permission tests, audit writes, idempotency handling, and route documentation are complete.

## Authentication, Company Scope, And Security

Tracking provider routes must enforce these controls before returning or mutating data:

- Authentication: every browser route uses the Saber session; provider webhook and service routes use signature verification or mutually approved service credentials.
- Company scope: every read, mutation, provider config, geofence, replay, webhook mapping, and outbox row is scoped by company before data access.
- Permissions: read routes require `loads.tracking.read`; provider and geofence admin routes require `loads.tracking.admin`; retry/replay routes require `loads.tracking.retry`; export and evidence package routes require `loads.tracking.export`; sensitive contact and precise-coordinate views require explicit contact/location permission.
- Secrets: provider API keys, OAuth refresh tokens, webhook secrets, client certificates, and shared secrets are stored only in approved secret storage. Database rows store secret references, last verification state, and redacted metadata only.
- Redaction: customer, carrier, and driver-facing payloads must not expose internal notes, financial fields, unrestricted precise coordinates, provider credentials, raw webhook headers, audit internals, or override details unless the visibility policy explicitly permits the field.
- Transport: provider webhooks must require HTTPS, signed payloads, timestamp tolerance, replay protection, payload size limits, and allowlisted provider identifiers.
- Logging: logs must include route, operation, company, provider, load id when known, event id, correlation id, result, and duration. Logs must not include secrets, raw tokens, full phone/email values, unrestricted coordinates for restricted roles, or full provider payloads.

## Provider Configuration

Provider configuration covers GPS, ELD, telematics, carrier portal, visibility provider, weather, traffic, and road-closure sources by company.

Required provider fields:

- `provider_id`
- `company_name`
- `provider_key`
- `provider_type`: `gps`, `eld`, `telematics`, `carrier_portal`, `visibility`, `weather`, `traffic`, or `road_closure`
- `display_name`
- `enabled`
- `secret_ref`
- `external_account_id`
- `allowed_event_types`
- `load_reference_mapping`
- `carrier_reference_mapping`
- `driver_reference_mapping`
- `rate_limits`
- `cost_limits`
- `webhook_secret_ref`
- `health_state`
- `last_success_at`
- `last_failure_at`
- `created_by`, `created_at`, `updated_by`, `updated_at`

Provider configuration changes must create audit events `tracking_provider_created`, `tracking_provider_updated`, `tracking_provider_disabled`, `tracking_provider_credentials_rotated`, and `tracking_provider_tested`. Audit evidence must include actor, company, provider id, changed non-secret fields, secret reference version, correlation id, route, and timestamp.

Stable errors:

- `tracking_provider_not_found`
- `tracking_provider_key_required`
- `tracking_provider_type_invalid`
- `tracking_provider_secret_ref_required`
- `tracking_provider_secret_unavailable`
- `tracking_provider_company_scope_required`
- `tracking_provider_cross_company_forbidden`
- `tracking_provider_credentials_invalid`
- `tracking_provider_config_audit_failed`

## Provider Health Dashboard

The provider health dashboard is implemented at `GET /api/loadboard/loads/tracking/provider-health`. It shows production provider state without exposing credentials.

Required response fields:

- `contract_version`
- `providers[]`
- `providers[].provider_id`
- `providers[].provider_key`
- `providers[].provider_type`
- `providers[].display_name`
- `providers[].status`: `healthy`, `degraded`, `failed`, `disabled`, or `unknown`
- `providers[].last_success_at`
- `providers[].last_failure_at`
- `providers[].recent_failures`
- `providers[].retry_backlog`
- `providers[].affected_load_count`
- `providers[].affected_load_refs`
- `providers[].affected_loads_route`
- `providers[].cost_state`
- `providers[].next_retry_at`
- `providers[].alert_state`

Operators must be able to filter by provider, status, provider type, and company scope. Provider failures must link to affected tracking records and integration failure actions where permitted. Alerts fire when failure rate, stale backlog, retry backlog, or cost thresholds exceed company policy.

Stable errors:

- `tracking_provider_health_query_failed`
- `tracking_provider_health_forbidden`
- `tracking_provider_health_scope_required`
- `tracking_provider_health_unavailable`

## Geofence Configuration

Geofence configuration supports pickup, delivery, yard, cross-dock, carrier terminal, and customer facility geofences. It is implemented under `/api/loadboard/loads/tracking/geofences`.

Route contract: GET/POST /api/loadboard/loads/tracking/geofences.

Required geofence fields:

- `geofence_id`
- `company_name`
- `location_id`
- `geofence_type`
- `facility_name`
- `latitude`
- `longitude`
- `radius_meters`
- `active`
- `notes`
- `created_by`, `created_at`, `updated_by`, `updated_at`

Validation rules:

- Latitude must be from `-90` through `90`.
- Longitude must be from `-180` through `180`.
- Radius must be company-configured and bounded; default production range is 50 through 5000 meters unless an approved facility rule overrides it.
- Optional `location_id` must exist inside the authenticated company before create or update succeeds.
- Geofences may not be created from map clicks without an explicit operator save and audit reason.
- Updates to coordinates, radius, active state, or facility mapping require audit evidence.

Stable errors:

- `tracking_geofence_not_found`
- `tracking_geofence_location_not_found`
- `tracking_geofence_location_lookup_failed`
- `tracking_geofence_facility_required`
- `tracking_geofence_coordinates_invalid`
- `tracking_geofence_radius_invalid`
- `tracking_geofence_company_scope_required`
- `tracking_geofence_cross_company_forbidden`
- `tracking_geofence_audit_failed`

## Geofence Event Detection

Geofence event detection is implemented at `POST /api/loadboard/loads/:id/tracking/geofence-events`. The detector converts provider, mobile, or trusted GPS points into enter/exit events and route milestone candidates.

Required event fields:

- `provider_event_id`
- `source`
- `geofence_id`
- `load_id`
- `stop_id`
- `event_type`: `enter` or `exit`
- `occurred_at`
- `latitude`
- `longitude`
- `accuracy_meters`
- `sequence`
- `idempotency_key`

Detection rules:

- Enter and exit events must be linked to a company-scoped load and configured geofence.
- Pickup arrival, pickup departure, delivery arrival, delivery departure, dwell start, dwell end, detention start, route deviation, and stop sequence mismatch are derived only after order validation.
- Duplicate events do not change active state twice.
- When latitude and longitude are supplied, enter events must be inside the configured geofence radius and exit events must be outside it.
- Supplying only one coordinate is rejected with `invalid_tracking_geofence_coordinates`.
- Impossible movement, bad coordinates, stale timestamps, unassigned carriers, and cross-company load references are preserved for review but do not corrupt active tracking state.
- Multi-stop loads use stop sequence and facility type before milestone completion.

Stable errors:

- `tracking_geofence_event_duplicate`
- `invalid_tracking_geofence_coordinates`
- `tracking_geofence_enter_outside_boundary`
- `tracking_geofence_exit_inside_boundary`
- `tracking_geofence_event_stale`
- `tracking_geofence_event_out_of_sequence`
- `tracking_geofence_event_impossible_movement`
- `tracking_geofence_event_load_not_found`
- `tracking_geofence_event_forbidden`
- `tracking_geofence_event_write_failed`

## Driver Mobile Integration Contract

Driver mobile integration is implemented at `POST /api/loadboard/tracking/mobile/events`. It accepts driver-origin tracking facts from approved mobile tools and stores only structured tracking evidence, never binary payloads.

Accepted event types:

- `location`
- `arrival`
- `departure`
- `photo`
- `signature`
- `note`

Required request fields:

- `mobile_event_id`
- `load_id`
- `event_type`
- `occurred_at`
- `sent_at`
- `timezone`
- `driver_id`
- `device_id`
- `company_key`
- `assignment_id`
- `assignment_ref`
- optional event-specific payload: coordinates, accuracy, note, photo document id, or signature document id

Validation requirements:

- Verify driver identity, device identity, company mapping, company-scoped load access, and assignment context before writing `load_events`.
- Reject cross-company, unassigned, stale, duplicate, malformed, incomplete location, or out-of-sequence events.
- Driver-submitted precise coordinates are masked or withheld according to privacy and consent policy before customer visibility.
- Photos and signatures are linked through Documents; no binary payload is stored directly in tracking event rows.

Stable errors:

- `tracking_mobile_driver_not_found`
- `tracking_mobile_device_required`
- `tracking_mobile_assignment_required`
- `tracking_mobile_cross_company_forbidden`
- `tracking_mobile_event_duplicate`
- `tracking_mobile_event_stale`
- `tracking_mobile_event_out_of_sequence`
- `tracking_mobile_location_incomplete`
- `invalid_tracking_mobile_sent_at`
- `invalid_tracking_mobile_timezone`
- `tracking_mobile_event_audit_failed`

## Carrier Portal Tracking Contract

Carrier portal integration is implemented at `POST /api/loadboard/tracking/carrier-portal/events`. It accepts carrier-origin ETA, location, check-call, document, exception, and contact update facts.

Accepted event types:

- `eta`
- `location`
- `check_call`
- `document`
- `exception`
- `contact_update`

Required request fields:

- `carrier_event_id`
- `carrier_id`
- `carrier_name`
- `portal_user_id`
- `company_key`
- `load_id`
- `event_type`
- `occurred_at`
- `submitted_at`
- event-specific payload

Validation requirements:

- Verify carrier portal user identity, carrier access to the related load, assigned carrier name, company key mapping, and authenticated company scope.
- Reject cross-company updates, unassigned carrier updates, inactive loads, stale events, malformed timestamps, and duplicate event ids.
- Carrier notes are internal by default unless explicitly submitted through a customer-visible field.
- Documents are routed through the Documents contract and linked to the tracking timeline after scan state allows viewing.

Stable errors:

- `tracking_carrier_portal_auth_invalid`
- `tracking_carrier_portal_load_not_assigned`
- `tracking_carrier_portal_cross_company_forbidden`
- `tracking_carrier_portal_event_duplicate`
- `tracking_carrier_portal_event_stale`
- `tracking_carrier_portal_load_inactive`
- `invalid_tracking_carrier_submitted_at`
- `tracking_carrier_portal_payload_invalid`
- `tracking_carrier_portal_audit_failed`

## Inbound Webhook Tracking Contract

Inbound provider webhooks are implemented at `POST /api/loadboard/tracking/webhooks/:provider_key`.

Required headers:

- `content-type: application/json`
- `x-sabertms-provider-signature`
- provider signature header configured for the provider
- provider timestamp header configured for the provider
- provider event id header when supplied by provider

Required body fields after provider normalization:

- `event_id`
- `provider_account_id`
- `company_name`
- `company_key` or configured company mapping
- `load_id`
- `load_reference`
- `event_type`
- `occurred_at`
- `received_at`
- `payload_hash`
- event-specific `payload`

Processing requirements:

- Verify provider identity, signature presence, timestamp tolerance, payload size, replay window, event id, company mapping, load reference, company/load scope, and payload hash.
- Store raw payload only in approved restricted storage when required for support; route logs receive a redacted summary.
- Handle provider retries idempotently. Duplicate delivery returns a duplicate-safe success response with the existing event id, writes `tracking_provider_webhook_duplicate` audit evidence, and writes no duplicate active-state change.
- Record failed webhook events for review with provider, company mapping result, failure reason, redacted payload hash, correlation id, retry eligibility, and the `tracking_provider_webhook_failed` audit operation.

Stable errors:

- `tracking_webhook_provider_unmapped`
- `tracking_webhook_signature_required`
- `tracking_webhook_timestamp_out_of_range`
- `tracking_webhook_payload_too_large`
- `tracking_webhook_company_mapping_failed`
- `tracking_webhook_load_reference_not_found`
- `tracking_webhook_event_stale`
- `invalid_tracking_webhook_event_id`
- `invalid_tracking_webhook_provider_account`
- `invalid_tracking_webhook_event_type`
- `invalid_tracking_webhook_occurred_at`
- `invalid_tracking_webhook_received_at`
- `invalid_tracking_webhook_payload_hash`
- `tracking_webhook_event_write_failed`
- `tracking_webhook_audit_failed`

## Outbound Tracking Event Publishing

Outbound publishing sends tenant-safe tracking events to customer systems, carrier systems, notification services, analytics, and internal consumers. Operators inspect delivery state under `GET /api/loadboard/tracking/outbox/events` and retry eligible rows under `POST /api/loadboard/tracking/outbox/events/:event_id/retry`.

Published event names:

- `tracking.updated`
- `tracking.eta_changed`
- `tracking.exception_created`
- `tracking.exception_resolved`
- `tracking.milestone_completed`
- `tracking.customer_update_sent`
- `tracking.gps_failed`
- `tracking.closed`

Required event envelope:

- `event_id`
- `event_contract_version`: `tracking.events.v1`
- `contract_version`: `tracking.v1`
- `event_key`
- `outbox_event_id`
- `company_name`
- `event_name`
- `occurred_at`
- `published_at`
- `source_route`
- `actor_type`
- `load_id`
- `load_number`
- `correlation_id`
- `idempotency_key`
- `payload`
- `redaction_profile`

Publishing requirements:

- Payloads must be company scoped and redacted before enqueue.
- Consumers must treat `event_id` and `idempotency_key` as idempotency keys.
- Failed deliveries move through retry with backoff, then dead-letter with operator review.
- Retry requests are company scoped, require tracking retry permission and CSRF, only accept `retry` or `dead_letter` rows, clear the dead-letter reason, schedule immediate next attempt, and write `tracking_outbox_retry_requested` audit evidence.
- Outbound delivery attempts must be auditable by event id, subscriber, company, status, response code, retry count, and failure reason.

Stable errors:

- `tracking_outbox_event_not_found`
- `tracking_outbox_subscriber_forbidden`
- `tracking_outbox_payload_redaction_failed`
- `tracking_outbox_delivery_failed`
- `tracking_outbox_retry_not_eligible`
- `tracking_outbox_retry_failed`
- `tracking_outbox_retry_audit_failed`
- `tracking_outbox_dead_lettered`

## Tracking Dependency Map

Tracking production readiness depends on these systems:

| Dependency | Use | V1 blocker |
| --- | --- | --- |
| Auth/session | Authentication, permissions, company scope | Yes |
| Loads | Source load, appointment, carrier, customer, stop, and status records | Yes |
| Load events | Tracking event history and active-state derivation | Yes |
| Idempotency store | Safe mutation, webhook, replay, and retry handling | Yes |
| Audit log | Operator and integration evidence | Yes |
| Tasks | Follow-up work, escalation, and stale tracking queues | Yes for operator actions |
| Documents | Photos, POD, signatures, and evidence attachments | Yes for document-linked tracking |
| Notifications | Customer updates, carrier requests, alerting | Yes for customer update workflows |
| STLoads | Loadboard visibility reconciliation only | Yes for STLoads visibility workflows |
| Provider integrations | GPS, ELD, telematics, weather, traffic, road closures | No for manual v1; yes when provider automation is enabled |
| Map service | Visual route and geofence display | No unless map is required by release scope |
| Database migrations | Durable provider, geofence, event, outbox, replay, and audit storage | Yes when related route is enabled |
| Customer visibility rules | Customer-safe payloads, exports, portal responses | Yes for customer-facing data |

Implementation tracker labels must match the backend dependency contract:

- `depends on: loads`
- `depends on: tasks`
- `depends on: documents`
- `depends on: loadboards`
- `depends on: auth`
- `depends on: notifications`
- `depends on: customer-updates`
- `depends on: provider-integrations`
- `depends on: tracking-migrations`
- `depends on: map-services`

Any dependency outage must degrade only the affected function. Manual check calls, manual ETA updates, event history, exports, and company-scoped reads remain usable when optional provider automation is unavailable.

## Provider Cost Controls

Provider cost controls apply to paid GPS refreshes, ELD calls, visibility provider calls, weather/traffic/road-closure lookups, customer update sends, and webhook retries.

Controls:

- Company-level daily and monthly provider call budgets.
- Provider-level request rate limits and burst limits.
- Load-level GPS refresh cooldowns.
- Operator-level manual refresh limits.
- Backoff and max-attempt limits for webhook and outbox retries.
- Duplicate suppression before paid provider calls.
- Cost attribution by company, provider, user, route, load, and event type.

Cost-control denials must use safe operator language and return stable errors:

- `tracking_provider_cost_limit_exceeded`
- `tracking_provider_rate_limited`
- `tracking_provider_refresh_cooldown_active`
- `tracking_provider_retry_budget_exhausted`
- `tracking_customer_update_send_limit_exceeded`
- `tracking_context_lookup_limit_exceeded`

Audit events are `tracking_provider_cost_allowed`, `tracking_provider_cost_denied`, `tracking_provider_rate_limited`, and `tracking_provider_budget_threshold_alerted`.

## Tracking Replay And Backfill Process

Replay/backfill is implemented under `/api/loadboard/tracking/replay-runs`. It reprocesses tracking events after provider outage, webhook failure, delayed data delivery, migration, or approved correction work.

Required replay request fields:

- `replay_reason`
- `company_name`
- `provider_id` or `source`
- `load_ids` or bounded filter
- `from_occurred_at`
- `to_occurred_at`
- `dry_run`
- `requested_by`
- `approval_id` when required

Replay requirements:

- Default to dry run for broad replays.
- Preserve original event ids, source ids, occurred timestamps, payload hashes, and idempotency keys.
- Do not overwrite active state until duplicate, source-priority, out-of-sequence, and company-scope checks pass.
- Report processed, applied, skipped duplicate, skipped stale, conflict, failed, and dead-letter counts.
- Audit every run start, approval, event decision, failure, and completion.

Stable errors:

- `tracking_replay_permission_required`
- `tracking_replay_scope_required`
- `tracking_replay_window_invalid`
- `tracking_replay_approval_required`
- `tracking_replay_already_running`
- `tracking_replay_idempotency_conflict`
- `tracking_replay_event_conflict`
- `tracking_replay_audit_failed`

## Source-Of-Truth Priority Rules

When tracking sources disagree, Saber preserves all facts in history and derives active tracking state through source priority, freshness, trust, and workflow policy.

Default active-state priority:

1. Supervisor-approved correction or override.
2. Verified geofence milestone from trusted GPS/mobile source.
3. Provider GPS, ELD, or telematics event with acceptable accuracy and freshness.
4. Driver mobile event from active assignment.
5. Carrier portal event from assigned carrier.
6. EDI 214 or provider webhook event with verified company/load mapping.
7. Manual check call or operator-entered location/ETA.
8. Customer-facing update record.
9. Weather, traffic, and road-closure context. Context explains risk but is not authoritative tracking state.

Rules:

- Active state must show source, confidence, and last updated time.
- Lower-priority data may add context but must not silently overwrite higher-priority confirmed milestones.
- Conflict resolution uses `tracking_source_conflict_resolution`. A source may update active state only when it is authoritative and its priority is higher than or equal to the current active source.
- When a lower-priority source disagrees with the current active source, the incoming fact remains in `load_events` history with `conflicting_source_preserved=true`, but active state remains with the higher-priority source.
- Customer updates and external context are context-only sources. They may explain risk or customer visibility, but they cannot become active operational tracking state.
- Supervisor-approved correction or override can supersede lower-priority GPS, mobile, portal, webhook, manual, customer, or context evidence when permission, reason, audit, and policy checks pass.
- Manual corrections require reason, actor, timestamp, original value, corrected value, and audit evidence.
- Customer-facing state must use the customer visibility allowlist after priority resolution.
- Event writes must persist `tracking_source`, `tracking_source_priority`, `tracking_source_confidence`, `active_state_allowed`, `conflicting_source_preserved`, and `source_priority_policy`.
- Location-bearing writes also persist proof-of-location trust fields: `location_trust_score`, `location_trust_level`, `low_trust_location`, `automatic_milestone_allowed`, and `location_trust_reasons`.
- Trust scoring uses source type, timestamp freshness, provider or device identity, GPS accuracy, manual override state, provider event id, and event-order validity.
- Low-trust location writes stay in history for audit review but cannot drive automatic milestone completion unless a later policy-approved workflow explicitly promotes them.

Stable errors:

- `tracking_source_conflict_detected`
- `tracking_source_priority_invalid`
- `tracking_source_low_trust`
- `tracking_source_correction_required`

## Duplicate Tracking Detection

Duplicate detection applies to active tracking records, carrier events, driver updates, GPS provider events, EDI 214 messages, webhook events, STLoads events, customer updates, and replayed events.

Duplicate keys:

- `(company_name, provider_key, provider_event_id)`
- `(company_name, source, external_event_id)`
- `(company_name, load_id, event_type, occurred_at, source, payload_hash)`
- `(company_name, load_id, idempotency_key)`
- `(company_name, carrier_id, portal_event_id)`
- `(company_name, driver_id, mobile_event_id)`

Handling:

- Exact duplicates return the original result or duplicate-safe success.
- Near duplicates are preserved for review but do not change active state twice.
- Duplicate active tracking records for the same load are surfaced in the inspector and routed to correction workflow.
- Duplicate suppression must be covered by idempotency and replay tests before production release.

Stable errors:

- `tracking_event_duplicate`
- `tracking_active_record_duplicate`
- `tracking_duplicate_conflict_review_required`
- `tracking_idempotency_key_required`
- `tracking_idempotency_conflict`

## Out-Of-Sequence Event Handling

Out-of-sequence detection protects active state from invalid operational order.

Invalid order examples:

- Delivered before pickup departure.
- Arrival after departure for the same stop.
- POD before delivery arrival.
- Pickup departure before pickup arrival.
- Delivery arrival before pickup departure unless policy permits drop-trailer exceptions.
- GPS jump backward beyond allowed route/mileage threshold.
- Impossible mileage or speed.
- Stop sequence mismatch on multi-stop loads.

Handling:

- Preserve the event in history with conflict state.
- Do not apply the event to active tracking state until reviewed or corrected.
- Show the issue in the tracking inspector with source, timestamps, reason, and suggested correction route.
- Allow authorized correction only through audited correction/override workflow.

Stable errors:

- `tracking_event_out_of_sequence`
- `tracking_event_impossible_movement`
- `tracking_event_stop_sequence_mismatch`
- `tracking_event_requires_review`
- `tracking_milestone_order_invalid`

## Weather, Traffic, And Road-Closure Context

Weather, traffic, and road-closure data is optional context for ETA risk, late-reason explanation, and operator prioritization. It is not authoritative tracking state.

Context provider requirements:

- Configured by company and provider type.
- Queried only for active loads and bounded route/appointment windows.
- Cost-limited and cached according to company policy.
- Stored separately from tracking events.
- Shown only when relevant to current route, appointment risk, or exception reason.
- Hidden or degraded when providers are unavailable.

Required context fields:

- `context_id`
- `company_name`
- `load_id`
- `provider_key`
- `context_type`: `weather`, `traffic`, or `road_closure`
- `severity`
- `summary`
- `affected_route_segment`
- `observed_at`
- `expires_at`
- `source_confidence`

Stable errors:

- `tracking_context_provider_unavailable`
- `tracking_context_lookup_failed`
- `tracking_context_payload_invalid`
- `tracking_context_not_applicable`
- `tracking_context_cost_limit_exceeded`

## Audit And Idempotency Requirements

Every tracking provider, geofence, webhook, mobile, carrier portal, outbox, replay, cost-control, source-priority, duplicate, and out-of-sequence decision must be auditable.

Audit evidence must include:

- `actor_user_id` or service actor
- `company_name`
- `route`
- `operation`
- `load_id` when applicable
- `provider_id` or source when applicable
- `event_id`
- `idempotency_key`
- `correlation_id`
- before/after values for controlled mutations
- redaction profile
- result
- timestamp

Idempotency requirements:

- Browser mutations use `idempotency-key`.
- Service, webhook, mobile, carrier portal, replay, and outbox routes use provider/source event ids plus payload hash and company scope.
- Duplicate idempotency keys with the same payload return the original result.
- Duplicate idempotency keys with a different payload return conflict and create no new side effect.
- In-progress keys return in-progress conflict and do not perform duplicate work.

## Stable Error Names

The implemented route surface already uses stable errors such as `missing_company_scope`, `load_not_found`, `tracking_cross_company_forbidden`, `loads_permission_forbidden`, `loads_csrf_required`, `loads_idempotency_required`, `loads_idempotency_conflict`, `loads_idempotency_in_progress`, `invalid_expected_updated_at`, `load_updated_by_another_user`, `tracking_payload_object_required`, `tracking_required_field_missing`, `tracking_action_write_failed`, `tracking_action_audit_failed`, `invalid_tracking_update_age`, `invalid_tracking_eta_risk`, `tracking_dashboard_query_failed`, `load_export_failed`, and `load_export_audit_failed`.

New provider integration work must add only documented, stable snake_case error names. Raw provider status text, stack traces, SQL errors, secret manager errors, and unredacted external payload errors must not be returned to operators or external callers.

## Production Readiness Acceptance Criteria

Tracking provider integration work is production ready only when all applicable criteria pass:

- No demo data, fake map points, placeholder ETA values, synthetic provider payloads, or fabricated tracking rows appear in production UI, API responses, exports, logs, or docs.
- Every enabled route is documented with implemented/planned status, method, path, permission, request shape, response shape, idempotency behavior, audit behavior, and stable errors.
- Authentication, company scope, permission, CSRF where applicable, service signature where applicable, redaction, and secret handling are tested.
- Provider credentials are stored only as approved secret references and never returned by health, config, logs, exports, audit views, or error responses.
- Provider health dashboard links degraded providers to affected loads and retry backlog without exposing secrets.
- Geofence configuration validates ownership, coordinates, radius, active state, timezone, and audit evidence.
- Geofence event detection covers enter, exit, duplicate suppression, boundary behavior, out-of-sequence events, multi-stop order, impossible movement, and milestone linking.
- Driver mobile, carrier portal, and inbound webhook contracts reject cross-company, stale, duplicate, unauthenticated, unassigned, and malformed events.
- Outbound tracking events use stable event ids, redacted tenant-safe payloads, retry, dead-letter handling, and idempotent consumer guidance.
- Cost controls block excessive paid provider calls and expose operator-safe denial reasons.
- Replay/backfill preserves idempotency, reports skipped/conflict/failure counts, and audits every run.
- Source-of-truth priority rules preserve conflicts in history and never silently overwrite higher-trust confirmed events.
- Duplicate and out-of-sequence event handling are covered by tests and inspector review states.
- Weather, traffic, and road-closure context is separated from authoritative tracking state and degrades safely.
- Observability includes route logs and metrics for provider health, webhook failures, replay runs, duplicate suppression, out-of-sequence events, cost denials, and context provider degradation.
- Production smoke tests verify authenticated success, unauthenticated rejection, company isolation, stable errors, audit rows, idempotency replay, and redaction.
- Release is blocked if any provider, webhook, geofence, replay, outbox, or context workflow can leak credentials, bypass company scope, create unaudited side effects, corrupt active tracking state, or expose restricted customer/driver/carrier data.
