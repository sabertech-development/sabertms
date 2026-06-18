# Saber Feature Library

The broad module set is preserved as the Saber Feature Library at `/saber-admin/feature-library`. The customer-facing Saber TMS starts as a clean shell, and features will be enabled one at a time later through the product surface registry.

Feature Library access is internal/admin only and requires `sabertech.admin.access`. Once that admin gate passes, the Feature Library inventory is fully ungated for internal build and QA: every `feature_library_visible` registry entry renders regardless of route-specific module permissions so admins can continue building while Starter TMS is finalized. The optional future permission `sabertech.feature_library.access` is documented only as a possible later boundary; it is not required in this pass. Backend permissions remain authoritative for every API. No Feature Library module is customer-visible unless explicitly enabled through the registry later. Normal users should not see feature-heavy navigation.

No subscription gating exists in this pass. No plan tiers exist in this pass. This pass does not add Stripe, checkout, paid-tier, price, entitlement, upgrade, billing-portal, or subscription middleware behavior.

Required groups:
- Core Operations Library
- Freight Expansion Library
- Network Library
- Finance/Admin Library
- Support Library

Current Feature Library inventory:
- Core Operations Library: Operations Command Center (`/operations`), Search (`/search`), Dashboard (`/dashboard`), Loads (`/loads`), Tasks (`/tasks`), Load Boards (`/load-boards`), Tracking (`/tracking`)
- Freight Expansion Library: LTL Orders (`/ltl-orders`), EDI / Tenders (`/edi`), Documents (`/documents`), Document Templates (`/document-templates`)
- Network Library: Customers (`/customers`), Shippers (`/shippers`), Carriers (`/carriers`), Assets (`/assets`), Locations (`/locations`)
- Finance/Admin Library: Rates (`/rates`), Reporting (`/reporting`), Accounting (`/accounting`), Factoring (`/factoring`), Carrier Payments (`/carrier-payments`), IFTA (`/ifta`), Fuel (`/fuel`), Settings (`/settings`), Integrations (`/integrations`), Compliance (`/compliance`), Audit (`/audit`), Search Quality (`/search-quality`)
- Support Library: Help (`/help`), Messages (`/messages`), Contact Log (`/contact-log`)

Admin smoke coverage uses `scripts/product-surface-separation-smoke.ps1` with environment variables only. The smoke covers `/saber-admin/login`, `/saber-admin/feature-library`, `GET /api/auth/session`, module group rendering, at least one authorized Feature Library open action, normal-user denial, no secrets in output, no placeholder modules, no fake rows, no auth loop, and no feature-heavy nav in the customer shell.

Customer smoke coverage uses `/tms`, `GET /api/auth/session`, and `POST /api/auth/logout`. It verifies no feature-heavy nav, no New Load button, no placeholder modules, no fake rows, no raw debug text, and no auth loop.

Future customer enablement order remains: Build Load / New Load, Loads, Documents, Push to STLoads, Tracking, Tasks, Customers, Carriers, Shippers / Locations, Messages / Contact Log.

This page preserves existing feature modules for internal build, test, QA, and deep-linking. It does not duplicate feature pages, fork the product, delete modules, weaken backend permissions, or create customer exposure by itself.

## Batch 03 Acceptance Contract

Backend API boundary checks stay outside the browser shell and remain enforced by route permissions. Normal users probing hidden APIs such as `GET /api/dashboard`, `GET /api/dashboard?section=summary`, `GET /api/search`, `GET /api/loadboard/loads`, `GET /api/finance/accounting`, `GET /api/finance/rates`, `GET /api/admin/settings`, and `GET /api/saber-admin/leads` must receive authenticated denial, permission denial, or tenant-safe unavailable states, never cross-company data, raw SQL, stack traces, provider payloads, credentials, tokens, or route internals.

Ordinary customer, broker, dispatcher, operator, trial, and company roles do not receive sabertech.admin.access or active sabertech.feature_library.access. Search, finance, module-read, company-admin, and legacy admin-like permissions do not unlock the Feature Library without `sabertech.admin.access`.

The customer shell keeps unknown customer routes safe. Unknown customer routes redirect safely to /tms. Authenticated normal users opening / redirect to /tms; unauthenticated visitors keep the public splash; expired or revoked sessions redirect safely to /login or /saber-admin/login as appropriate. Redirects do not preserve next, redirect, return_to, hash, or unsafe query values.

Help remains out of normal customer navigation and Settings remains out of normal customer navigation until each route is separately proven customer-safe and intentionally enabled. Mobile, collapsed, drawer, keyboard, overflow, cached, and history-restored navigation stay shell-only and must not reveal disabled future-module controls.

Admin launch-as-customer and impersonation boundary is explicit: this pass does not add impersonation. A future launch-as-customer flow must be labeled, auditable, reversible, and separate from the real admin Feature Library context.

Admin deep-link regression coverage preserves hard-refresh/direct navigation for mounted internal modules when the session has `sabertech.admin.access`. The final product-surface acceptance sweep confirms the Feature Library shell remains complete for build/test while normal customer flows stay clean.
