# Saber TMS / STLoads API Routes

Source of record for the load board: `StevenClarkDev/STLoads`, `rust-port` only.

Load board portal:
`https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`

## Integration Rule

Saber TMS should treat STLoads as the load board of record. Saber owns operator workflow, internal load records, and broker-side audit. STLoads owns published board state, carrier marketplace state, booking, chat, and STLoads reconciliation.

For portal-origin API calls, STLoads frontend nginx exposes:

```text
/api/stloads/*
```

and rewrites that prefix to the STLoads backend. Therefore the Saber -> STLoads publish route should be:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
```

Required auth for STLoads TMS lifecycle routes:

```text
Content-Type: application/json
x-tms-shared-secret: <shared secret>
```

or a bearer token with one of these STLoads permissions:

```text
manage_tms_operations
access_admin_portal
manage_dispatch_desk
manage_loads
```

## Current Saber TMS Scaffold

### Backend

Current local backend API prefix:

```text
/api
```

Implemented routes:

```text
GET  /api/health
GET  /api/auth/session
POST /api/auth/login
POST /api/auth/logout
GET  /api/loadboard/loads
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET  /api/search?q={query}&scope={scope}
GET  /api/search/views
POST /api/search/views
PUT  /api/search/views/:id
DELETE /api/search/views/:id
```

Current database scaffold:

```text
users
user_sessions
loads
load_events
customers
carriers
locations
contacts
roles
user_roles
role_permissions
documents
messages
tasks
invoices
```

Current search database support:

```text
pg_trgm enabled for fuzzy lookup indexes
trigram indexes on load numbers, names, emails, MC/DOT numbers, location fields, document names, message text, task titles, and invoice numbers
btree indexes on status, updated timestamps, foreign keys, ownership keys, and due dates
```

Current search contract:

```text
GET /api/search
```

Backend provider registry:

```text
LoadSearchProvider       -> loads table
EventSearchProvider      -> load_events joined to loads
CustomerSearchProvider   -> customers table
CarrierSearchProvider    -> carriers table
LocationSearchProvider   -> locations table
ContactSearchProvider    -> contacts table
DocumentSearchProvider   -> documents table
MessageSearchProvider    -> messages table
InvoiceSearchProvider    -> invoices table
TaskSearchProvider       -> tasks table
LoadboardSearchProvider  -> local loadboard read model until STLoads remote search is added
```

Authentication:

```text
Requires sabertms_session cookie.
401 -> {"error":"authentication_required"} when no valid session exists.
403 -> {"error":"forbidden"} when an authenticated user lacks base search access.
```

Permission model:

```text
search.read       -> required for every search request
search.loads      -> loads and loadboard scopes
search.network    -> customers, carriers, locations, contacts, and network scopes
search.documents  -> documents and messages scopes
search.accounting -> invoices scope
search.admin      -> events/audit scope
```

Query parameters:

```text
q         -> search term, minimum 2 characters unless a filter is present
scope     -> all | loads | events | customers | carriers | locations | contacts | documents | messages | invoices | tasks | loadboard | network
status    -> optional status filter
date_from -> optional YYYY-MM-DD or RFC3339 lower bound
date_to   -> optional YYYY-MM-DD or RFC3339 upper bound
limit     -> optional page size, capped at 100
cursor    -> optional numeric offset cursor from the previous response
sort      -> updated_desc | updated_asc | relevance | status
```

Result contract:

```text
results[]
  id
  title
  result_type -> load | event | customer | carrier | location | contact | document | message | invoice | task | loadboard_post
  status
  reference
  updated
  summary
  href
  score optional
  matched_fields optional
  actions optional
    label
    href
    method -> GET | POST
    permission optional
    kind -> primary | secondary
next_cursor optional
```

Search result actions:

```text
Load       -> Open, Audit, Push to STLoads
Customer   -> Open, New Load, Contact
Carrier    -> Open, Assign, Compliance
Location   -> Open, Plan Stop
Contact    -> Open, Log Contact
Document   -> Open, Download
Invoice    -> Open, Mark Review
Message    -> Open
Task       -> Open
Loadboard  -> Open
```

Current search frontend behavior:

```text
/search renders a sticky operator toolbar backed by GET /api/search
/search supports query, scope, status, date range, limit, sort, cursor, result count, and active filter count
/search supports keyboard controls: / focuses search, Escape clears selection, arrows move selection, Enter opens the selected result
/search uses a dense desktop table, compact mobile rows, and a right-collapsible inspector
Top command search calls GET /api/search?q={query}&limit=9 after a 250ms debounce, shows the top 8 grouped by result type, and links View all to /search?q={query}
Top command search ignores stale request tokens, supports arrows, Enter, Shift+Enter, Escape, and closes on route changes
```

Current saved search views contract:

```text
GET /api/search/views
  -> returns only views owned by the authenticated user

POST /api/search/views
  body: { name, query, scope, filters, sort }
  -> creates a user-owned saved view

PUT /api/search/views/:id
  body: { name, query, scope, filters, sort }
  -> updates only when :id belongs to the authenticated user

DELETE /api/search/views/:id
  -> deletes only when :id belongs to the authenticated user

Frontend /search saved views panel slides in from the right, supports Save View, Apply View, Rename View, and Delete View, and applies a view by updating the /search URL.
```

### Frontend Routes

Implemented page routes:

```text
/login
/
/search
/loads
/tasks
/load-boards
/tracking
/ltl-orders
/edi
/customers
/shippers
/assets
/carriers
/locations
/rates
/documents
/document-templates
/reporting
/accounting
/factoring
/carrier-payments
/ifta
/fuel
/settings
/integrations
/compliance
/audit
/help
/messages
/contact-log
```

### Current Saber Nav Groups

Operations:

```text
Search
Dashboard
Loads
Tasks
Load Boards
Tracking
LTL Orders
EDI / Tenders
Documents
Doc Templates
```

Network:

```text
Customers
Shippers
Assets
Carriers
Locations
```

Finance:

```text
Rates
Reporting
Accounting
Factoring
Carrier Payments
IFTA
Fuel
```

Admin:

```text
Settings
Integrations
Compliance
Audit
```

Support:

```text
Help
Messages
Contact Log
```

## Current STLoads Rust-Port Routes

### Frontend Pages

```text
/
/dashboard
/loads
/loads/new
/loads/:load_id/edit
/loads/:load_id
/execution/legs/:leg_id
/chat
/profile
/desk/:desk_key
/auth/login
/admin-login
/auth/register
/auth/verify-otp
/auth/forgot-password
/auth/reset-password
/auth/onboarding
/admin
/admin/payments
/admin/master-data
/admin/onboarding-reviews
/admin/account-lifecycle
/admin/users
/admin/users/role/:role_key
/admin/change-password
/admin/loads
/admin/loads/:load_id
/admin/roles
/admin/stloads
/admin/stloads/operations
/admin/stloads/reconciliation
```

### STLoads User Nav / Subnav

General:

```text
Dashboard -> /dashboard
```

Load Management:

```text
My Loads -> /loads
Create Load -> /loads/new
```

Dispatch Desks:

```text
Quote Desk -> /desk/quote
```

STLOADS Integration:

```text
STLOADS Ops -> /admin/stloads
Reconciliation -> /admin/stloads/reconciliation
```

Communication:

```text
Messages -> /chat
```

Account:

```text
My Profile -> /profile
Onboarding -> /auth/onboarding
Admin -> /admin
```

### STLoads Backend Route Groups

Root health:

```text
GET /health
```

Auth:

```text
GET  /auth
GET  /auth/health
GET  /auth/roles
GET  /auth/permissions
GET  /auth/account-statuses
GET  /auth/session-contract
GET  /auth/rbac-contract
GET  /auth/public-role-counts
GET  /auth/session
POST /auth/login
POST /auth/logout
POST /auth/register
POST /auth/verify-otp
POST /auth/otp/resend
POST /auth/forgot-password
POST /auth/reset-password
GET  /auth/onboarding-screen
POST /auth/onboarding
GET  /auth/profile-screen
POST /auth/profile
POST /auth/change-password
POST /auth/profile/documents/upload
POST /auth/profile/documents/{document_id}
POST /auth/profile/documents/{document_id}/upload
POST /auth/profile/documents/{document_id}/verify-blockchain
POST /auth/profile/documents/{document_id}/delete
POST /auth/onboarding/documents/upload
GET  /auth/onboarding/documents/{document_id}/file
```

Dispatch:

```text
GET  /dispatch
GET  /dispatch/health
GET  /dispatch/contract
GET  /dispatch/legacy-statuses
GET  /dispatch/load-board
GET  /dispatch/load-board?tab={tab}
GET  /dispatch/desk/{desk_key}
POST /dispatch/desk/legs/{leg_id}/follow-up
GET  /dispatch/load-builder
POST /dispatch/loads
GET  /dispatch/loads/{load_id}/builder
POST /dispatch/loads/{load_id}/update
GET  /dispatch/loads/{load_id}
POST /dispatch/loads/{load_id}/documents
POST /dispatch/documents/{document_id}
POST /dispatch/documents/{document_id}/verify-blockchain
POST /dispatch/load-board/{leg_id}/book
```

Execution:

```text
GET  /execution
GET  /execution/health
GET  /execution/contract
GET  /execution/leg-event-types
GET  /execution/legs/{leg_id}
POST /execution/legs/{leg_id}/actions
POST /execution/legs/{leg_id}/location
```

Marketplace:

```text
GET  /marketplace
GET  /marketplace/health
GET  /marketplace/contract
GET  /marketplace/offer-statuses
GET  /marketplace/chat-workspace
GET  /marketplace/chat-workspace?conversation_id={conversation_id}
POST /marketplace/offers/{offer_id}/review
POST /marketplace/conversations/{conversation_id}/messages
POST /marketplace/conversations/{conversation_id}/read
```

Master data:

```text
GET  /master-data
GET  /master-data/health
GET  /master-data/catalog
GET  /master-data/load-creation
GET  /master-data/screen
POST /master-data/countries
POST /master-data/cities
POST /master-data/load-types
POST /master-data/equipments
POST /master-data/commodity-types
POST /master-data/locations
POST /master-data/countries/delete
POST /master-data/cities/delete
POST /master-data/load-types/delete
POST /master-data/equipments/delete
POST /master-data/commodity-types/delete
POST /master-data/locations/delete
```

Payments:

```text
GET  /payments
GET  /payments/health
GET  /payments/contract
GET  /payments/escrow-statuses
GET  /payments/webhook-events
POST /payments/legs/{leg_id}/fund
POST /payments/legs/{leg_id}/hold
POST /payments/legs/{leg_id}/release
POST /payments/connect/onboarding-link
POST /payments/webhooks/stripe
```

TMS / STLoads handoff:

```text
GET  /tms
GET  /tms/health
GET  /tms/contract
GET  /tms/handoff-statuses
GET  /tms/dispatch-statuses
GET  /tms/webhook-surfaces
GET  /tms/reconciliation-actions
POST /tms/push
POST /tms/queue
POST /tms/requeue
POST /tms/withdraw
POST /tms/close
POST /tms/webhook/status
POST /tms/webhook/bulk-status
POST /tms/webhook/cancel
POST /tms/webhook/close
```

Admin:

```text
GET  /admin
GET  /admin/health
GET  /admin/stloads/operations
GET  /admin/stloads/operations?status={status}
GET  /admin/stloads/reconciliation
GET  /admin/stloads/reconciliation?action={action}
POST /admin/stloads/sync-errors/{sync_error_id}/resolve
GET  /admin/users
POST /admin/users
GET  /admin/users/{user_id}/profile
POST /admin/users/{user_id}/profile
POST /admin/users/{user_id}/account
POST /admin/users/{user_id}/delete
GET  /admin/users/role/{role_key}
GET  /admin/roles/permissions
POST /admin/roles/{role_key}/permissions
GET  /admin/onboarding-reviews
POST /admin/users/{user_id}/review
GET  /admin/loads
GET  /admin/loads?tab={tab}
POST /admin/loads/{load_id}/review
```

Realtime:

```text
GET /realtime/ws?token={token}
GET /realtime/ws?token={token}&conversation_id={conversation_id}&topics={topics}
```

## Saber Routes To Create

These routes should be created in Saber TMS to connect the systems cleanly.

### STLoads Connection Settings

```text
GET  /api/integrations/stloads/config
PUT  /api/integrations/stloads/config
POST /api/integrations/stloads/test
GET  /api/integrations/stloads/health
```

Purpose:

```text
Store portal base URL, shared secret reference, environment label, timeout policy, retry policy, and enabled flag.
```

### Publish Load To STLoads

```text
POST /api/loadboard/stloads/push
POST /api/loadboard/stloads/queue
POST /api/loadboard/stloads/withdraw
POST /api/loadboard/stloads/close
POST /api/loadboard/stloads/requeue
```

Outbound STLoads targets:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/queue
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/withdraw
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/close
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/requeue
```

Minimum `push` payload mapping:

```text
Saber load id -> tms_load_id
Saber tenant/company id -> tenant_id
Saber load number -> external_handoff_id
Customer/account type -> party_type
Mode -> freight_mode
Equipment -> equipment_type
Commodity -> commodity_description
Weight -> weight
Weight unit -> weight_unit
Piece count -> piece_count
Hazmat flag -> is_hazardous
Origin city/state/zip/country/address -> pickup_*
Pickup appointment/window -> pickup_window_*
Destination city/state/zip/country/address -> dropoff_*
Delivery appointment/window -> dropoff_window_*
Target board rate -> board_rate
Currency -> rate_currency
Operator email/id -> pushed_by
Saber module -> source_module
```

### STLoads Sync State In Saber

```text
GET  /api/loadboard/stloads/handoffs
GET  /api/loadboard/stloads/handoffs/:id
GET  /api/loadboard/stloads/events
GET  /api/loadboard/stloads/errors
POST /api/loadboard/stloads/errors/:id/resolve
POST /api/loadboard/stloads/handoffs/:id/retry
```

Purpose:

```text
Track what Saber sent, what STLoads accepted, current handoff status, failures, retries, and operator resolution.
```

### STLoads Webhooks Back Into Saber

```text
POST /api/webhooks/stloads/status
POST /api/webhooks/stloads/bulk-status
POST /api/webhooks/stloads/cancel
POST /api/webhooks/stloads/close
POST /api/webhooks/stloads/booked
POST /api/webhooks/stloads/message
```

Purpose:

```text
Receive STLoads lifecycle changes and update Saber load board status, carrier assignment, audit trail, and notifications.
```

### Saber Loadboard Read Model

```text
GET  /api/loadboard/loads
POST /api/loadboard/loads
GET  /api/loadboard/loads/:id
PATCH /api/loadboard/loads/:id/status
GET  /api/loadboard/loads/:id/events
GET  /api/loadboard/loads/:id/stloads
```

Currently implemented:

```text
GET  /api/loadboard/loads
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
```

Still needed:

```text
GET /api/loadboard/loads/:id
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/stloads
```

## Saber Nav / Subnav To Add

The current `Load Boards` area should become the operator integration surface.

Load Boards main nav:

```text
Board Monitor -> /load-boards
Publish Queue -> /load-boards/publish-queue
STLoads Handoffs -> /load-boards/stloads
Sync Errors -> /load-boards/sync-errors
Webhook Events -> /load-boards/webhooks
```

Loads subnav:

```text
Overview -> /loads/:id
Stops -> /loads/:id/stops
Rates -> /loads/:id/rates
Documents -> /loads/:id/documents
Loadboard -> /loads/:id/loadboard
Events -> /loads/:id/events
```

Integrations subnav:

```text
STLoads -> /integrations/stloads
API Keys -> /integrations/api-keys
Webhook Logs -> /integrations/webhook-logs
Retry Policy -> /integrations/retry-policy
```

Admin subnav:

```text
Users -> /settings/users
Roles -> /settings/roles
Audit -> /audit
Feature Flags -> /settings/features
```

## Implementation Notes

1. Saber should not mirror the entire STLoads UI. It should expose broker/operator controls and link out to the load board portal when a full STLoads workspace is needed.
2. Saber writes to STLoads through TMS handoff routes, not directly into the STLoads database.
3. Saber should persist every outbound request and inbound webhook in local audit tables before and after network calls.
4. Use idempotency keys for push/queue/withdraw/close/requeue.
5. The first production path should be `POST /api/loadboard/stloads/push` in Saber calling the portal route:

```text
POST https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/api/stloads/tms/push
```
