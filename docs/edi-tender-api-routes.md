# EDI Tender API Routes

EDI tender API route documentation covers the `/edi` browser route and the load-owned API route family under `/api/loadboard/loads/tenders`. Routes are authenticated, company-scoped, partner-scoped where partner restrictions apply, permission-gated, rate-limited, audited, and versioned as `edi.tenders.v1` when the response is API-shaped. Writes require `x-sabertms-csrf: loads.v1`, an idempotency key, and `expected_updated_at` when mutating an existing tender.

STLoads remains the loadboard of record. These routes manage Saber TMS tender intake, review, local load creation intent, payload evidence, partner health evidence, and recovery workflow. They do not publish, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records unless a future route explicitly documents that integration contract.

## Browser Route

| Method | Route | Status | Auth | Permission | Request | Response |
| --- | --- | --- | --- | --- | --- | --- |
| GET | `/edi` | implemented | session | session decides visible controls | none | Leptos EDI / Tenders workspace backed by API rows |

## Read Routes

| Method | Route | Status | Permission | Query Parameters | Response Shape |
| --- | --- | --- | --- | --- | --- |
| GET | `/api/loadboard/loads/tenders` | implemented | `loads.tenders.read` | `q`, `status`, `customer`, `partner`, `owner`, `deadline`, `date_range`, `lane`, `mode`, `equipment`, `commodity`, `pricing_state`, `capacity_state`, `duplicate_state`, `validation_state`, `edi_api_state`, `archive_scope`, `sort`, `limit`, `cursor` | `CustomerTenderListResponse` with `contract_version`, `tenders`, `next_cursor`, `limit`, `cursor` |
| GET | `/api/loadboard/loads/tenders/:tender_id` | implemented | `loads.tenders.read` | none | `CustomerTenderDetailResponse` with `contract_version`, `tender`, `route` |
| GET | `/api/loadboard/loads/tenders/:tender_id/events` | implemented | `loads.tenders.read` | `limit`, `cursor` | `CustomerTenderEventsResponse` with `contract_version`, `tender_id`, `events`, `route` |
| GET | `/api/loadboard/loads/tenders/:tender_id/raw-payload` | implemented | `loads.tenders.raw_payload` | none | `CustomerTenderPayloadResponse` with `contract_version`, `tender_id`, `payload`, `restricted`, `route` |
| GET | `/api/loadboard/loads/tenders/:tender_id/parsed-payload` | implemented | `loads.tenders.payload` | none | `CustomerTenderPayloadResponse` with parsed payload and restricted flags |
| GET | `/api/loadboard/loads/tenders/export` | implemented | `loads.tenders.export` | same filter set as list; export-specific row cap applies | CSV stream with `contract_version` route metadata and redacted allowlist columns |
| GET | `/api/loadboard/loads/tenders/partners/health` | implemented | `loads.tenders.partner_admin` | `customer`, `partner`, `state`, `limit`, `cursor` | `CustomerTenderPartnerHealthResponse` with acceptance rate, rejection rate, late acknowledgments, failed transmissions, mapping failures, reprocess count, duplicate messages, SLA misses, health score, route target, and redacted company/partner scope |
| GET | `/api/loadboard/loads/tenders/partners/:partner_id/health` | implemented | `loads.tenders.partner_admin` | `limit`, `cursor` | partner-specific health detail with the same health-score fields |
| GET | `/api/loadboard/loads/tenders/dashboard` | implemented | `loads.tenders.read` | `date_range`, `partner`, `customer` | aggregate tender counts plus data-quality counts for missing references, bad mapping, stuck outbound, late acknowledgment, duplicate control numbers, missing partner profile, parser failures, expired tenders, and orphaned generated loads |
| GET | `/api/loadboard/loads/tenders/:tender_id/legal-hold` | implemented | `loads.tenders.admin` | none | legal/audit hold state, reason, release state, audit summary |

## Mutation Routes

| Method | Route | Status | Permission | Request Shape | Response Shape |
| --- | --- | --- | --- | --- | --- |
| POST | `/api/loadboard/loads/tenders` | implemented | `loads.tenders.create` | persisted tender intake fields; partner, customer, lane, payload references, idempotency key | created tender response with `contract_version`, `tender_id`, `state`, `route` |
| POST | `/api/loadboard/loads/tenders/bulk` | implemented | `loads.tenders.read` plus action-specific permission | `action`, `tender_ids`, optional `confirmed`, `notes`, `reason`, `owner`, CSRF, idempotency key | `CustomerTenderBulkResponse` with preview or confirmed row results |
| POST | `/api/loadboard/loads/tenders/:tender_id/accept` | implemented | `loads.tenders.accept` | `expected_updated_at`, optional notes, idempotency key | `CustomerTenderMutationResponse` with local `load_id` when created |
| POST | `/api/loadboard/loads/tenders/:tender_id/reject` | implemented | `loads.tenders.reject` | `expected_updated_at`, `reason_code`, optional compatible `reason_code=` notes, optional notes, idempotency key | `CustomerTenderMutationResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/hold` | implemented | `loads.tenders.hold` | `expected_updated_at`, hold reason, owner, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/owner` | implemented | `loads.tenders.assign` | `expected_updated_at`, owner, reason, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/pricing-review` | implemented | `loads.tenders.pricing_review` | `expected_updated_at`, review reason, queue, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/capacity-review` | implemented | `loads.tenders.capacity_review` | `expected_updated_at`, review reason, queue, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/duplicate-resolution` | implemented | `loads.tenders.duplicate_resolution` | `expected_updated_at`, resolution, candidate id, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/validation-resolution` | implemented | `loads.tenders.validation_correction` | `expected_updated_at`, corrected field values, resolution notes, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/retry-response` | implemented | `loads.tenders.retry` | `expected_updated_at`, response type, idempotency key | `CustomerTenderActionResponse` |
| POST | `/api/loadboard/loads/tenders/:tender_id/create-load` | implemented | `loads.tenders.load_creation` | `expected_updated_at`, load mapping, idempotency key | `CustomerTenderMutationResponse` with `load_id` |
| PUT | `/api/loadboard/loads/tenders/:tender_id/legal-hold` | implemented | `loads.tenders.admin` | `expected_updated_at`, hold state, reason, owner, source, optional release reason, idempotency key | legal/audit hold mutation response |
| POST | `/api/loadboard/loads/tenders/auto-reject-rules` | implemented | `loads.tenders.rules` | rule definition and idempotency key | rule create/update response |
| POST | `/api/loadboard/loads/tenders/:tender_id/replay` | implemented | `loads.tenders.admin` | replay scope, `expected_updated_at`, idempotency key | replay request response |

## Planned Or Scaffolded Routes

These routes are referenced by the frontend, documentation, or route contracts but still need full backend implementation or integration hardening before production use. They must keep the same authentication, company scope, partner scope, CSRF, idempotency, concurrency, audit, and permission model as the implemented route family.

| Method | Route | Status | Permission | Purpose |
| --- | --- | --- | --- | --- |
| POST | `/api/loadboard/loads/tenders/:tender_id/request-change` | planned | `loads.tenders.update` or partner-capability permission | request partner/customer tender changes |
| GET | `/api/loadboard/loads/tenders/:tender_id/revisions` | planned | `loads.tenders.read` | list tender updates and preserved previous values |
| GET | `/api/loadboard/loads/tenders/:tender_id/revisions/:version` | planned | `loads.tenders.read` | read one tender version |
| POST | `/api/loadboard/loads/tenders/:tender_id/updates` | planned | integration-authenticated partner route | ingest customer/partner tender updates |
| GET | `/api/loadboard/loads/tenders/:tender_id/cancellation` | planned | `loads.tenders.read` | read cancellation evidence |
| POST | `/api/loadboard/loads/tenders/:tender_id/cancellation` | planned | `loads.tenders.update` | process inbound cancellation evidence |
| GET | `/api/loadboard/loads/tenders/:tender_id/acknowledgments` | implemented | `loads.tenders.read` | list partner acknowledgments from `customer_tender_acknowledgments` |
| GET | `/api/loadboard/loads/tenders/:tender_id/acknowledgments/:ack_id` | planned | `loads.tenders.read` | read one partner acknowledgment |
| GET | `/api/loadboard/loads/tenders/:tender_id/acknowledgments/:ack_id/payload` | planned | `loads.tenders.raw_payload` | read restricted acknowledgment payload |
| POST | `/api/loadboard/loads/tenders/:tender_id/acknowledgments` | implemented | `loads.tenders.acknowledgments` | record 997/999/824 partner acknowledgments with CSRF, idempotency, partner scope, and audit |
| GET | `/api/loadboard/loads/tenders/:tender_id/response-sla/alerts` | planned | `loads.tenders.read` | read response deadline alerts |
| POST | `/api/loadboard/loads/tenders/:tender_id/response-sla/alerts` | planned | `loads.tenders.update` | acknowledge or create response SLA alert evidence |
| GET | `/api/loadboard/loads/tenders/auto-accept-rules` | planned | `loads.tenders.rules` | list auto-accept rules |
| POST | `/api/loadboard/loads/tenders/auto-accept-rules` | planned | `loads.tenders.rules` | create auto-accept rule |
| PATCH | `/api/loadboard/loads/tenders/auto-accept-rules/:rule_id` | planned | `loads.tenders.rules` | update auto-accept rule |
| DELETE | `/api/loadboard/loads/tenders/auto-accept-rules/:rule_id` | planned | `loads.tenders.rules` | delete auto-accept rule |
| POST | `/api/loadboard/loads/tenders/:tender_id/auto-accept` | planned | `loads.tenders.accept` | guarded auto-accept execution |
| GET | `/api/loadboard/loads/tenders/auto-reject-rules` | planned | `loads.tenders.rules` | list auto-reject rules |
| PATCH | `/api/loadboard/loads/tenders/auto-reject-rules/:rule_id` | planned | `loads.tenders.rules` | update auto-reject rule |
| DELETE | `/api/loadboard/loads/tenders/auto-reject-rules/:rule_id` | planned | `loads.tenders.rules` | delete auto-reject rule |
| POST | `/api/loadboard/loads/tenders/:tender_id/auto-reject` | planned | `loads.tenders.reject` | guarded auto-reject execution |
| GET | `/api/loadboard/loads/tenders/handling-rules` | planned | `loads.tenders.rules` | list lane/customer handling rules |
| POST | `/api/loadboard/loads/tenders/handling-rules` | planned | `loads.tenders.rules` | create handling rule |
| PATCH | `/api/loadboard/loads/tenders/handling-rules/:rule_id` | planned | `loads.tenders.rules` | update handling rule |
| DELETE | `/api/loadboard/loads/tenders/handling-rules/:rule_id` | planned | `loads.tenders.rules` | delete handling rule |
| POST | `/api/loadboard/loads/tenders/handling-rules/conflicts` | planned | `loads.tenders.rules` | validate rule conflicts |
| GET | `/api/loadboard/loads/tenders/response-calendars` | planned | `loads.tenders.rules` | list deadline calendars |
| POST | `/api/loadboard/loads/tenders/response-calendars` | planned | `loads.tenders.rules` | create deadline calendar |
| PATCH | `/api/loadboard/loads/tenders/response-calendars/:calendar_id` | planned | `loads.tenders.rules` | update deadline calendar |
| DELETE | `/api/loadboard/loads/tenders/response-calendars/:calendar_id` | planned | `loads.tenders.rules` | delete deadline calendar |
| POST | `/api/loadboard/loads/tenders/response-calendars/evaluate` | planned | `loads.tenders.rules` | evaluate deadline calendar |
| GET | `/api/loadboard/loads/tenders/:tender_id/payload-retention` | planned | `loads.tenders.payload` | read payload retention state |
| POST | `/api/loadboard/loads/tenders/:tender_id/payload-retention/cleanup` | planned | `loads.tenders.admin` or compliance | schedule reviewed retention cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/raw` | planned | `loads.tenders.admin` or compliance | destructive raw payload cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/parsed` | planned | `loads.tenders.admin` or compliance | destructive parsed payload cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/acknowledgments` | planned | `loads.tenders.admin` or compliance | destructive acknowledgment payload cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/responses` | planned | `loads.tenders.admin` or compliance | destructive response payload cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/parser-logs` | planned | `loads.tenders.admin` or compliance | destructive parser log cleanup |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/payload-retention/hard-delete` | planned | `loads.tenders.admin` or compliance | approved hard-delete workflow after hold checks |
| POST | `/api/loadboard/loads/tenders/:tender_id/payload-replay` | planned | `loads.tenders.admin` or `edi.replay` | replay tender payload handling |
| POST | `/api/loadboard/loads/tenders/payload-backfill` | planned | `loads.tenders.admin` or `edi.replay` | backfill payload parsing state |
| POST | `/api/loadboard/loads/tenders/:tender_id/dead-letter/retry` | planned | `loads.tenders.admin` or `edi.replay` | retry dead-letter record |
| POST | `/api/loadboard/loads/tenders/:tender_id/dead-letter/suppress` | planned | `loads.tenders.admin` | suppress dead-letter record |
| POST | `/api/loadboard/loads/tenders/:tender_id/dead-letter/correct` | planned | `loads.tenders.validation_correction` | correct dead-letter source issue |
| POST | `/api/loadboard/loads/tenders/:tender_id/notes` | planned | `loads.tenders.update` | create internal tender note |
| DELETE | `/api/loadboard/loads/tenders/:tender_id/notes/:note_id` | planned | `loads.tenders.update` | delete permitted internal tender note |
| POST | `/api/loadboard/loads/tenders/:tender_id/parse` | planned | `loads.tenders.admin` | reparse tender payload |
| POST | `/api/loadboard/loads/tenders/:tender_id/link-load` | planned | `loads.tenders.load_creation` | link existing local load |
| POST | `/api/loadboard/loads/tenders/:tender_id/load-rollback` | planned | `loads.tenders.admin` | reviewed local load rollback |

## Middleware And Error Contract

Protected reads require authentication, company scope, partner scope where applicable, route permission, and read rate limits. Protected writes require authentication, company scope, partner scope where applicable, route permission, write rate limits, `x-sabertms-csrf: loads.v1`, idempotency key, current `expected_updated_at`, validated payload, and audit evidence before side effects.

Common stable errors include `loads_csrf_required`, `loads_idempotency_required`, `loads_idempotency_conflict`, `customer_tender_concurrency_required`, `customer_tender_updated_by_another_user`, `customer_tender_partner_scope_required`, `invalid_customer_tender_query`, `invalid_customer_tender_status`, `invalid_customer_tender_archive_scope`, `customer_tender_reject_reason_required`, `invalid_customer_tender_reject_reason`, `edi_tender_incident_mode_active`, `customer_tender_dashboard_audit_failed`, `customer_tender_partner_health_audit_failed`, `customer_tender_legal_hold_active`, `customer_tender_payload_hold_active`, and `customer_tender_destructive_action_blocked`.

## Batch 03 Advanced Controls

The full advanced-control matrix is `docs/edi-tender-advanced-controls.md`. It documents duplicate tender rules, revision review, cancellation handling, reject reason governance, deadline SLA timers, outbound retry policy, partner credential rotation evidence, data quality dashboard, partner health score, customer-specific acceptance rules, financial variance review, incident mode, and customer-safe notification previews. Runtime route coverage remains on the implemented route family above plus Admin Integrations credential routes: `GET /api/admin/integrations`, `POST /api/admin/integrations/:integration_id/rotate-secret`, and `GET /api/admin/integrations/:integration_id/events`.

When `EDI_TENDERS_INCIDENT_MODE` is enabled, unsafe intake, accept, reject, create-load, acknowledgment recording, retry-response, and bulk accept/reject/reprocess/retry routes fail closed with `edi_tender_incident_mode_active`; read-only review, partner health, dashboard, event history, hold, owner, pricing review, capacity review, duplicate resolution, validation resolution, and export stay available where permissions allow.
