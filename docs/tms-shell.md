# Saber TMS Customer Shell

The customer-facing Saber TMS starts as a clean shell at `/tms`, with `/home` as the same safe shell alias. Normal login and signup route to `/tms`; Saber Tech admin login stays separate at `/saber-admin`.

The broad module set is preserved as the Saber Feature Library. The customer-facing Saber TMS starts as a clean shell with a starter Build Load / New Load draft workflow sourced from the Loads Feature Library record. No subscription gating exists in this pass. No plan tiers exist in this pass.

Feature Library access is internal/admin only. Backend permissions remain authoritative for every API, and no Feature Library module is customer-visible unless explicitly enabled through the registry later. Normal users should not see feature-heavy navigation.

The clean shell hydrates identity from `GET /api/auth/session` and signs out through `POST /api/auth/logout`. It renders Saber TMS branding, session-backed company/account identity, sign out, and the starter Build Load / New Load workflow. The starter workflow stays inside `/tms`; it does not link ordinary users into `/loads` or `/loads/new`.

The starter Route step uses the existing authenticated `GET /api/places/autocomplete?input=:query&limit=5` server proxy for pickup and drop-off suggestions. The Google Maps key belongs in backend config as `GOOGLE_MAPS_API_KEY`; it is not sent to the browser. Mileage remains a pending/ready-to-estimate shell state and does not display fake miles until a real distance calculation route is added.

Customer-visible surfaces must not show operations, network, finance, admin, full support navigation, global command search, dashboard widgets, raw API route labels, provider payloads, stack traces, fake rows, placeholder module cards, upgrade prompts, Stripe copy, or price/plan copy. Build Load / New Load is allowed only as the starter `/tms` draft workflow until the production Loads module is explicitly enabled for customers.

Future enablement order:
- Loads
- Documents
- Push to STLoads
- Tracking
- Tasks
- Customers
- Carriers
- Shippers / Locations
- Messages / Contact Log

This shell keeps frozen Command Center, Search, Dashboard, Tasks, Load Boards, and Loads scope records intact. Those modules remain preserved for internal/admin build and QA through the Feature Library until a later registry change explicitly enables customer visibility.

## Batch 03 Boundary Hardening

Backend API boundary checks remain authoritative. Normal customer sessions must not receive hidden module data from `GET /api/dashboard`, `GET /api/dashboard?section=summary`, `GET /api/search`, `GET /api/loadboard/loads`, `GET /api/finance/accounting`, `GET /api/finance/rates`, `GET /api/admin/settings`, or `GET /api/saber-admin/leads`; the safe outcomes are authenticated denial, permission denial, or tenant-safe unavailable states. Responses must not include cross-company data, raw SQL, stack traces, provider payloads, credentials, tokens, or route internals.

Ordinary customer, broker, dispatcher, operator, trial, and company roles do not receive sabertech.admin.access or any active sabertech.feature_library.access permission. Legacy permissions such as `search.admin`, finance read/admin permissions, module read permissions, and company admin permissions do not grant Feature Library access without `sabertech.admin.access`.

Authenticated normal users opening / redirect to /tms. Unauthenticated visitors can still see the public splash, and `/saber-admin/login` remains the separate admin entry. Unknown customer routes redirect safely to /tms, while expired or revoked sessions redirect safely to /login or /saber-admin/login based on the route family.

Current account access rule: every authenticated account outside the reserved Saber Tech bootstrap `admin` / `Admin` path can access the customer shell at `/tms` and `/home`. Customer-shell entry is not gated by `search_admin`, `search_operator`, `company.admin`, finance/admin-like read permissions, LTL role permissions, or the absence of module permissions. Those permissions may affect hidden module APIs, but they do not block the clean customer shell.

Help remains out of normal customer navigation until the route is proven customer-safe, route-backed, non-internal, and free of raw route labels, provider payloads, operational debug details, internal/admin links, placeholder records, and fake support content. Settings remains out of normal customer navigation until it is proven customer-safe and route-backed for customer account settings only.

No pre-auth flicker is allowed. While `GET /api/auth/session` is loading, hidden feature pages must show only blank-safe or customer-shell-safe loading copy and must not render Operations, Network, Finance, Admin, New Load, Search, Dashboard, Loads, Tasks, raw route labels, user identity, company identity, permissions, tokens, or API response details.

Mobile, collapsed, drawer, keyboard, overflow, cached, and history-restored navigation stay shell-only. Local storage, session storage, remembered last route, browser back/forward, hash fragments, and query strings must not restore hidden navigation, hidden feature pages, global search, New Load, raw route labels, stale company identity, stale user identity, or preserved module links for normal users.

Redirects do not preserve next, redirect, return_to, hash, or unsafe query values. Clean-shell links and action hrefs must not expose `/loads`, `/dashboard`, `/tasks`, `/load-boards`, `/tracking`, `/ltl-orders`, `/edi`, `/documents`, `/customers`, `/assets`, `/rates`, `/accounting`, `/settings`, `/messages`, or `/contact-log` unless the registry explicitly enables that feature later.

Admin launch-as-customer and impersonation boundary: no customer impersonation launch is implemented in this pass. If added later, it must be clearly labeled, auditable, reversible back to `/saber-admin` or `/saber-admin/feature-library`, and must not confuse real admin identity with customer identity or leak tokens, credentials, provider payloads, cross-company records, or fake customer-visible data.

Admin deep-link regression coverage keeps `/dashboard`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/ltl-orders`, `/edi`, `/documents`, `/customers`, `/carriers`, `/assets`, `/locations`, `/rates`, `/accounting`, `/settings`, `/audit`, `/messages`, and `/contact-log` available to internal/admin users with `sabertech.admin.access`.

Final product-surface acceptance sweep evidence must confirm the clean shell, root/session behavior, role permission boundary, no hidden desktop/mobile/collapsed/cached/history/deep-link exposure, Help and Settings decisions, Feature Library build/test access, no subscription gating, no plan/price/entitlement logic, no deleted modules, no fake rows, no placeholder module cards, backend permissions authoritative, and no broken auth.
