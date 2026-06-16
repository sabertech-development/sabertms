# Load Boards Customer-Specific Posting Profiles

Document: `docs/loadboards-customer-posting-profiles.md`

Load Boards customer-specific posting profiles define how each customer's load details may appear on STLoads. Backend contract `load_board_customer_specific_posting_profiles(` owns the supported profile keys, operator labels, default action, restricted fields, and audit events.

This adds no backend route. Profiles are read-model and enforcement metadata on existing Load Boards routes.

Customer profiles are customer-specific rules for what may be posted, required approval, allowed lanes, blocked carriers, visibility restrictions, rate display, and expiration behavior. Matching is same-company profile scope only: profile matching must first select the customer profile for the authenticated tenant, then use a default fallback profile when no explicit customer profile exists.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads/export`

## Profiles

| Profile | Default action | Restricted fields |
| --- | --- | --- |
| full detail posting | allow | none |
| masked pickup/delivery | mask | exact pickup, exact delivery |
| masked customer | mask | customer name, customer contact |
| no visible rate | mask | visible rate, rate math, margin |
| approval-required posting | approval_required | public board exposure, unapproved details |
| no-public-board posting | block | public board exposure |

Audit events are `loadboard_customer_posting_profile_applied`, `loadboard_customer_posting_profile_approval_required`, and `loadboard_customer_posting_profile_blocked`.

Customer-specific posting profiles must be backend-owned. The browser may render profile state and disabled actions, but it must not invent profile rules, approvals, masked values, or public board eligibility. Enforce profiles in create, retry, refresh, bulk posting, exports, and inspector views. Test coverage must include profile matching, default fallback, blocked posting, redaction, bulk enforcement, permissions, tenant isolation, and same-company profile scope.

STLoads remains the load board of record. Customer-specific posting profiles govern local Saber TMS handoff readiness and public detail exposure; they must not directly write STLoads database tables.
