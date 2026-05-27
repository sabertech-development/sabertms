# EDI Tender API Integration Tests

EDI tender API integration tests cover the `/api/loadboard/loads/tenders` route family and the `/edi` browser entry point. The suite must verify authenticated access, unauthenticated access, tenant isolation, trading partner isolation, permissions, invalid inputs, rate limits, idempotency, and conflict responses before EDI / Tenders is production-ready.

STLoads remains the loadboard of record. These tests verify Saber TMS EDI tender workflow behavior only; they must not publish, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records.

## Required Route Coverage

| Route | Required Tests |
| --- | --- |
| `GET /api/loadboard/loads/tenders` | authenticated read, unauthenticated rejection, company scope, partner scope, filters, pagination, invalid query values, rate limit |
| `GET /api/loadboard/loads/tenders/:tender_id` | authenticated detail read, cross-company not found, partner forbidden, permission denial |
| `GET /api/loadboard/loads/tenders/:tender_id/events` | authenticated event read, company scope, partner scope, event redaction |
| `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` | raw-payload permission, restricted denial, payload redaction, missing payload behavior |
| `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` | payload permission, partner scope, parser evidence |
| `GET /api/loadboard/loads/tenders/export` | export permission, filter fidelity, redaction, row caps, audit evidence |
| `GET /api/loadboard/loads/tenders/partners/health` | partner admin permission, partner scope, unhealthy dependency behavior |
| `GET /api/loadboard/loads/tenders/partners/:partner_id/health` | partner-specific access, unauthorized partner denial |
| `GET /api/loadboard/loads/tenders/dashboard` | authenticated aggregate read, company scope, empty aggregate behavior |
| `POST /api/loadboard/loads/tenders` | authenticated create, unauthenticated rejection, company override denial, partner required, partner forbidden, CSRF, idempotency, validation errors |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | accept permission, CSRF, idempotency replay, stale conflict, partner forbidden, local load creation guard |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | reject permission, CSRF, idempotency replay, stale conflict, invalid reason handling |
| `POST /api/loadboard/loads/tenders/:tender_id/hold` | hold permission, CSRF, idempotency replay, stale conflict, audit evidence |
| `POST /api/loadboard/loads/tenders/:tender_id/owner` | assign permission, CSRF, idempotency replay, stale conflict, invalid owner handling |
| `POST /api/loadboard/loads/tenders/:tender_id/pricing-review` | pricing review permission, accounting visibility separation, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/:tender_id/capacity-review` | capacity review permission, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution` | duplicate resolution permission, invalid candidate handling, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution` | validation correction permission, invalid correction handling, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | retry permission, rate limit, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/:tender_id/create-load` | load creation permission, duplicate load guard, CSRF, idempotency, stale conflict |
| `POST /api/loadboard/loads/tenders/auto-reject-rules` | rules permission, CSRF, idempotency, invalid rule handling |
| `POST /api/loadboard/loads/tenders/:tender_id/replay` | admin permission, replay scope validation, CSRF, idempotency |

## Authentication And Authorization

Unauthenticated requests must be rejected before tenant, partner, permission, rate-limit, idempotency, audit, or database side effects. Authenticated users without the route permission must receive a permission denial. `loads.tenders.admin` is the tender admin override for tender route policies. Read-only `loads.tenders.read` must not authorize protected mutations, restricted payload reads, exports, partner administration, rule changes, replay, or local load creation.

## Tenant And Partner Isolation

Every route must be scoped to the authenticated company. Cross-company tender ids must return `customer_tender_not_found` or an equivalent non-leaking not-found response. Partner-restricted users with `edi.partner:{partner}` may see only permitted partner tenders. Unauthorized partner access returns `customer_tender_partner_forbidden`; blank partner filters or blank partner permission scopes return `customer_tender_partner_scope_required`.

## Invalid Inputs

Integration tests must cover invalid sort, status, deadline, date range, generic filter, state filter, archive scope, company override fields, malformed UUIDs, invalid owner, invalid reason, invalid correction, invalid replay scope, and malformed idempotency key. Stable error names include `invalid_customer_tender_sort`, `invalid_customer_tender_status`, `invalid_customer_tender_deadline`, `invalid_customer_tender_date_range`, `invalid_customer_tender_filter`, `invalid_customer_tender_state_filter`, `invalid_customer_tender_archive_scope`, and `customer_tender_company_override_forbidden`.

## Middleware Failures

Write tests must cover missing or invalid `x-sabertms-csrf: loads.v1`, missing idempotency key, conflicting idempotency key, in-flight idempotency key, rate-limited requests, stale `expected_updated_at`, and audit-write failure behavior where the route can safely surface a stable failure without side effects.

Stable errors include `loads_csrf_required`, `loads_idempotency_required`, `loads_idempotency_conflict`, `loads_idempotency_in_progress`, `rate_limited`, `customer_tender_concurrency_required`, and `customer_tender_updated_by_another_user`.

## Completion Standard

This task is complete when the route family has contract coverage that proves authentication, authorization, tenant isolation, partner isolation, CSRF, idempotency, rate limits, invalid input handling, stale-write conflicts, export controls, payload restrictions, partner admin controls, rules/replay/admin controls, and route documentation stay wired together.
