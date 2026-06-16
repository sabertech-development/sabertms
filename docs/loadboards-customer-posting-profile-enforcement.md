# Load Boards Customer Posting Profile Enforcement

Document: `docs/loadboards-customer-posting-profile-enforcement.md`

Load Boards customer posting profile enforcement applies customer profile rules before push, queue, requeue, bulk publish, and template-based posting. Backend contract `load_board_customer_posting_profile_enforcement(` owns the route list, gates, failure codes, and audit events.

This adds no backend route. It documents enforcement for existing and planned Load Boards posting paths.

This enforcement contract covers customer-specific rules for what may be posted, required approval, allowed lanes, blocked carriers, visibility restrictions, rate display, and expiration behavior. It must enforce in create, retry, refresh, bulk posting, exports, and inspector views without creating STLoads side effects when a profile blocks posting.

## Enforced Routes

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/templates/:template_id/create-load`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/export`

## Required Gates

- profile lookup
- profile matching
- default fallback
- blocked posting
- bulk enforcement
- permissions
- tenant isolation
- same-company profile scope
- restricted field masking
- approval status check
- no-public-board block
- audit before handoff

## Failure Codes

- `customer_posting_profile_missing`
- `customer_posting_profile_approval_required`
- `customer_posting_profile_public_board_blocked`
- `customer_posting_profile_template_blocked`

## Audit Events

- `loadboard_customer_posting_profile_enforced`
- `loadboard_customer_posting_profile_enforcement_blocked`
- `loadboard_customer_posting_profile_template_blocked`

Profile enforcement must run after authentication, company scope, permission, CSRF, idempotency, and customer profile lookup, but before STLoads handoff intent or template-based posting creates public board exposure. Blocked actions return plain English operator-safe reasons and create No STLoads side effect.

STLoads remains the load board of record. Customer posting profile enforcement governs local Saber TMS readiness and does not directly write STLoads database tables.
