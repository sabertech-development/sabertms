# Operations Permission Regression Matrix

This matrix is the release gate for Operations permission regressions. It applies to `GET /api/operations/visibility-contract`, `GET /api/operations/command-center`, Operations exports, inspectors, notifications, audit views, and all Operations-owned mutation controls.

STLoads remains the loadboard of record. This matrix does not create or mutate STLoads records.

## Role Matrix

| Role | Tables | Inspectors | Exports | Notifications | Audit fields | Private notes | Contact details | Precise coordinates | Margin | Cost | Override details | Destructive actions |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| admin | full internal | full internal | permitted with audit | permitted | visible | visible | visible | visible | visible | visible | visible | permitted with audit and confirmation |
| dispatcher | operational fields | operational fields | standard operational export | permitted for assigned work | hidden | hidden | limited by assignment | hidden | hidden | hidden | hidden | denied |
| tracking | tracking operational fields | tracking and carrier response fields | tracking-safe export | permitted for tracking work | hidden | hidden | limited by assignment | hidden unless explicitly permitted | hidden | hidden | hidden | denied |
| billing | billing queue fields | accounting and document readiness fields | accounting export permitted | permitted for billing work | hidden unless admin | hidden | hidden | hidden | visible where permitted | visible where permitted | hidden | denied |
| document owner | document readiness fields | document and audit-safe metadata | document export permitted | permitted for document workflow | hidden unless admin | hidden | hidden | hidden | hidden | hidden | hidden | denied |
| manager | operational overview | operational overview | manager export permitted | permitted for supervised work | hidden unless admin | hidden | limited summary only | hidden | summary only where permitted | hidden | hidden | risky actions require supervisor review |
| customer-visible | customer allowlist only | customer allowlist only | customer-safe export only | customer-safe notifications only | denied | denied | denied | denied | denied | denied | denied | denied |
| carrier-visible | carrier allowlist only | carrier allowlist only | carrier-safe export only | carrier-safe notifications only | denied | denied | denied except approved dispatch contact | denied | denied | denied | denied | denied |
| restricted | minimal operational identity only | no restricted inspector values | denied | denied | denied | denied | denied | denied | denied | denied | denied | denied |

## Field Allowlists

Customer-visible responses may expose only: load number, status, customer-safe origin, customer-safe destination, pickup window, delivery window, next action, and customer-safe milestone state.

Carrier-visible responses may expose only: load number, status, origin, destination, equipment type, pickup window, delivery window, next action, and carrier-safe assignment state.

Internal standard operators may see operational queue fields such as module, title, status, urgency, severity, SLA state, owner, due time, blocking state, customer, carrier, source route, and next action.

Billing users may see accounting fields only when the current session has `accounting.read`, `operations.financials.view`, `operations.admin`, or `search.admin`.

Admin users may see audit fields and override details only when the current session has `operations.admin` or `search.admin`.

## Field Denylists

These fields must stay denied unless explicitly allowed by the role matrix and route permission contract:

- audit fields
- private notes
- internal notes
- contact details
- precise coordinates
- margin
- cost data
- invoice cost detail
- raw provider payloads
- credentials
- tokens
- restricted payloads
- override details
- destructive action controls

Denied users must receive operator-safe errors such as `authentication_required`, `forbidden`, or `company_scope_required`. The UI and API must not reveal the hidden value, the field length, raw SQL, stack traces, provider payloads, credentials, tokens, private notes, or cross-company identifiers.

## Surface Rules

Tables must render only allowed columns for the current role. Hidden fields must not be present as text, data attributes, hidden cells, export-only values, or serialized frontend state.

Inspectors must render permitted detail sections only. Denied sections should be absent or disabled with plain-English reason text.

Exports must apply the same allowlist and denylist as the table or selected records, then record export actor, company, route, filters, selected records, row count, redaction profile, correlation id, and timestamp.

Notifications must use customer-safe or carrier-safe fields when sent outside the company. Internal notifications must still deny margin, cost, private notes, coordinates, contacts, audit fields, override details, credentials, tokens, and raw provider payloads unless explicitly permitted.

Audit views must be company scoped. Restricted users may see that an audit event exists only when permitted, and redacted old and new values must remain redacted.

Destructive actions must require explicit permission, company scope, idempotency where applicable, confirmation, reason where applicable, and audit evidence. Unauthorized users must not see enabled destructive controls.

## Cross-Company Isolation

Every Operations route must derive company scope from the authenticated session. Query parameters, selected record ids, export requests, bulk review requests, inspector selection, and saved view state must not allow cross-company access or inference.

If a selected record does not belong to the current company, the route must return an operator-safe denial and the UI must not render stale or restricted values.

## Regression Tests

Backend tests must cover:

- `GET /api/operations/visibility-contract` field allowlist and denylist behavior.
- Standard operator denial of private notes, contact details, precise coordinates, margin, cost, audit fields, and override details.
- Accounting-only visibility for margin, cost, revenue impact, and invoice state.
- Admin-only visibility for audit fields, restricted payloads, and override details.
- Command center redaction of restricted values.
- Cross-company isolation for command center, audit, export, bulk review, exceptions, saved views, and preferences.
- Operator-safe errors for authentication, authorization, and company-scope failures.

Frontend tests must cover:

- Tables hide restricted columns for denied roles.
- Inspectors hide or disable restricted actions and sections.
- Export controls are unavailable without export permission.
- Notification and customer-visible surfaces use allowlisted fields only.
- Destructive action controls are disabled or hidden for unauthorized users.
- No restricted data is kept in hidden DOM, route text, serialized state, or fallback placeholder rows.

## Release Blockers

The Operations section is release blocked when the matrix is missing, route documentation is stale, a role/action pair is untested, a denied field appears in any UI or API response, a forbidden route returns raw error details, a cross-company record can be inferred, an unauthorized destructive action is enabled, or export and notification redaction do not match `GET /api/operations/visibility-contract`.
