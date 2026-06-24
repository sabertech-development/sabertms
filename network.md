# Network Production Freeze

This file tracks the remaining enterprise Network production-freeze work across Customers, Shippers, Carriers, Assets, Locations, and their cross-module relationships. Complete batches in order. Each batch is complete only when frontend, backend, middleware/permissions, route docs, evidence docs, and targeted checks for that batch are done together.

Rules:
- Remove each completed batch from this file only after implementation and targeted verification pass.
- Record every browser route and backend API route touched, added, changed, or confirmed in `apiroutes.md` in the same batch.
- Run only targeted checks for the batch. Do not run full builds, full test suites, `cargo check`, `cargo compile`, `npm build`, deploy, commit, or push unless explicitly approved.
- Do not add fake/demo network records.
- Preserve tenant boundaries, authenticated session requirements, route permissions, CSRF, idempotency, audit evidence, stable redacted errors, restricted redaction, and support-safe diagnostics.
- Follow the current enterprise UI/UX hierarchy: dark enterprise UI, compact summaries, route-backed tables, filters, right inspector, collapsed support details, no raw/debug copy, no overlap.

## Definition Of Done

Every Network batch is done only when:

- The selected batch is implemented or explicitly documented as intentionally unsupported.
- All touched, added, changed, or confirmed browser/API routes are recorded in `apiroutes.md`.
- Evidence is recorded in the Network freeze evidence artifact.
- Targeted checks for that batch pass or a blocker is documented with owner/remediation.
- No fake/demo network records are added.
- Tenant boundaries, permissions, CSRF, idempotency, audit, redaction, stable errors, and support-safe diagnostics are preserved.
- The completed batch is removed from `network.md`.

## Do Not Build Yet

Do not implement undecided Network writes until the `Network Write Surface Decision Matrix` marks the surface as `implement_now`.

For undecided, future, unsupported, policy-blocked, or provider-dependent writes:

- Keep browser actions disabled or support-safe.
- Return stable unavailable/unsupported errors from backend routes if a route exists.
- Do not create partial write behavior, fake data, hidden mutations, provider side effects, or cross-module sync side effects.
- Document the decision, route impact, owner, and future trigger in Network freeze evidence and `apiroutes.md`.

## Route Documentation Rule

Every batch must update `apiroutes.md` with:

- Browser routes touched, added, changed, or confirmed.
- Backend API routes touched, added, changed, or confirmed.
- Mutation requirements: permission, CSRF, idempotency, stale-write guard, audit, and redaction.
- Export/import requirements: permission, row caps, generated timestamp, import/export id or audit reference, redaction, skipped rows, dry-run evidence, and empty-export behavior.
- No-route-impact statement when a batch changes only docs, scripts, source checks, or evidence.

## Evidence Artifact Naming

Use these artifacts unless a batch explicitly documents a different owner-approved path:

- Network freeze evidence: `docs/network-scope-freeze.md`
- Network route/evidence checker: `scripts\network-freeze-evidence-check.ps1`
- Network database readiness checker: `scripts\network-db-readiness-check.ps1`
- Network observability checker: `scripts\network-observability-freeze-check.ps1`
- Network browser smoke evidence: `e2e/network_visual_smoke.spec.ts`
- Network authenticated lifecycle smoke: `e2e/network_authenticated_lifecycle.spec.ts`

## Final Production Readiness Status Fields

Network final evidence must record:

- `final_freeze_status`
- `owner_signoff_status`
- `database_readiness_status`
- `compile_runtime_status`
- `route_inventory_status`
- `write_surface_decision_status`
- `cross_module_relationship_status`
- `permission_redaction_status`
- `audit_evidence_status`
- `import_export_status`
- `observability_status`
- `accessibility_browser_status`
- `disaster_recovery_status`

## Scope

Browser routes:
- `/network`
- `/network/search`
- `/network/contacts`
- `/network/approvals`
- `/network/risk`
- `/network/data-quality`
- `/customers`
- `/customers/:customer_id`
- `/shippers`
- `/carriers`
- `/carriers/:carrier_id`
- `/carriers/:carrier_id/performance`
- `/assets`
- `/assets/:asset_id/maintenance`
- `/assets/:asset_id/shop-appointments`
- `/assets/:asset_id/assignments`
- `/locations`
- `/locations/:location_id`

Primary API route families:
- `GET /api/customers`
- `GET /api/shippers`
- `GET /api/carriers`
- `GET /api/assets`
- `GET /api/locations`

Related route families must be documented when touched or confirmed:
- create, update, archive, restore, block, unblock, duplicate-review, merge, import, export, support, diagnostics, and task routes for Customers, Shippers, Carriers, Assets, and Locations
- contacts, documents, notes, communication preferences, notification, API subscription, webhook delivery, legal hold, data retention, stale review, owner labels, data quality, and approval routes
- Network command center, global search, contact ledger, approval queue, risk/watchlist, bulk operation, portal exposure, data repair, and disaster recovery routes
- external identifier, security boundary test, record timeline, freshness/confidence, notification/SLA, historical snapshot, reporting/analytics, migration/backfill, and support runbook routes
- data classification, field ownership, API consumer registry, contract deprecation, seed/test governance, performance/scale, concurrency/conflict, degraded mode, localization/regional, evidence retention, kill switch, and production support handoff routes
- Loads, New Load, Tasks, Documents, Tracking, Load Boards, LTL, Finance, Compliance, Audit, Messages, Contact Log, and Search routes when referenced by network evidence

## Network Module Map

| Module | Browser Routes | Primary API Family | Owns Writes | Reads From |
| --- | --- | --- | --- | --- |
| Customers | `/customers`, `/customers/:customer_id` | `/api/customers` | customer profile, hierarchy, preferences, credit/finance policy links, communication/portal settings, restrictions | loads, invoices, carriers, shippers, locations, tasks, documents |
| Shippers | `/shippers` | `/api/shippers` | shipper profile, pickup rules, access rules, commodity/packaging/document rules, linked customers/locations | customers, locations, loads, documents, tasks |
| Carriers | `/carriers`, `/carriers/:carrier_id`, `/carriers/:carrier_id/performance` | `/api/carriers` | carrier profile, authority, insurance, compliance, payment profile, lanes, preferences/restrictions | loads, assets, finance, documents, tasks |
| Assets | `/assets`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/shop-appointments`, `/assets/:asset_id/assignments` | `/api/assets` | asset profile, assignment, maintenance, inspections, incidents, fuel/energy, telematics, permits, lifecycle | carriers, drivers, loads, locations, finance, documents |
| Locations | `/locations`, `/locations/:location_id` | `/api/locations` | location profile, geocode, geofence, hours, appointment/access rules, safety/security, yard/terminal/port/rail fields | customers, shippers, carriers, loads, tracking, weather |
| Network Command Center | `/network`, `/network/search`, `/network/contacts`, `/network/approvals`, `/network/risk`, `/network/data-quality` | documented route family only | network health rollups, search, contacts, approvals, watchlist, bulk governance, data quality, owner queues | all network modules and related product modules |
| Cross-Module Relationships | network support/evidence surfaces | documented route family only | relationship decisions, data quality blockers, correction logs, repair workflows when supported | all network modules and related product modules |

## Network Status Model

Use these status values in Network evidence docs and release summaries:

- `not_started`: work is identified but no route/evidence pass has started.
- `in_progress`: implementation or evidence is underway.
- `blocked`: progress requires owner decision, approved database target, provider access, policy decision, or explicitly approved compile/runtime check.
- `evidence_complete`: targeted evidence passed under the current constraints, but owner signoff is still pending.
- `owner_signed_off`: required business/security/database owner has approved the evidence.
- `production_ready`: all required evidence, route docs, DB readiness, allowed runtime checks, and owner signoffs are complete.

## Network UI/UX Standards

Network routes must use a consistent master-data workspace pattern.

Required layout:
- Shared Network module header with module status, data freshness, permission state, import/export readiness, release blockers, and safe next action.
- Compact summary strip with route-backed counts, health/risk signals, stale-data counts, duplicate candidates, blocked records, active/inactive counts, and redaction state.
- Route-backed table with stable density, sticky headers where useful, controlled horizontal overflow, loading, empty, denied, degraded, and unavailable states.
- Saved views and filter chips for every Network table where filtering is supported.
- Right inspector for selected records with summary, lifecycle, relationships, restrictions, notes, documents, tasks, audit, support-safe details, and scoped safe next actions.
- Collapsed support diagnostics by default.
- No raw API URLs, SQL labels, stack traces, debug copy, provider payloads, deploy/IBM text, or unrestricted restricted values in visible UI.

Financial/action patterns:
- Network mutations must be selected-record scoped, never global or ambiguous.
- High-risk actions require confirmation modals with reason, impact, selected record, permission state, and audit reference where required.
- Confirmation modals must be used for archive, restore, block, unblock, merge, purge, legal hold, release hold, approve import, apply correction, update restricted instructions, update remittance/banking, update tax/compliance identifiers, geocode overwrite, and provider sync actions.
- Disabled actions must explain the safe blocker without exposing raw internals.

Redaction display patterns:
- Use consistent `Restricted` or module-specific redaction labels for hidden contacts, private notes, restricted instructions, bank/remittance/tax fields, insurance documents, compliance documents, precise locations, telematics/provider data, customer-specific rules, carrier-private data, and asset cost/accounting data.
- Do not show blank cells for restricted values unless the table explicitly labels the redaction state.
- Support-only fields remain collapsed and permissioned.

Responsive behavior:
- Desktop first viewport must show summary, table, and inspector without overlap.
- Laptop width must keep filters compact and tabs usable.
- Tablet width may stack inspector below the table but must keep actions scoped and visible.
- Narrow/mobile width must prevent text/control overlap, preserve horizontal table scroll, and keep support details collapsed.
- Long customer, shipper, carrier, asset, location, contact, address, and provider names must wrap or truncate professionally with accessible labels.

Accessibility:
- Keyboard navigation must reach filters, saved views, table rows, inspector actions, confirmations, imports, exports, and support details.
- Focus states must be visible.
- Modals must trap focus and restore focus on close.
- Status, risk, redaction, and action buttons require screen-reader labels.
- Status must not rely on color alone.
- Reduced-motion preferences must be respected.

## Master Data Governance

- Define data ownership labels, record owner, steward, approver, review cadence, source of truth, stale-data policy, duplicate prevention, merge policy, archive/restore policy, purge policy, legal hold, sandbox records, and seed reference data rules.
- Every network module must distinguish production records, test fixtures, sandbox records, seed/reference records, imported records, provider-synced records, and manually created records.
- Data quality corrections must be route-owned and audited. Browser-only correction state is not production evidence.

## Lifecycle State Machines

Every network record must define supported and unsupported states.

Shared states:
- active
- inactive
- onboarding
- needs review
- blocked
- archived
- restored
- legal hold
- duplicate candidate
- merged

Asset-specific states:
- available
- assigned
- out of service
- maintenance
- reserved
- retired
- sold/disposed

Location-specific states:
- active
- inactive
- restricted access
- appointment required
- blocked
- under review
- archived

Unsupported transitions must fail closed with stable errors, route docs, and audit evidence.

## Network Write Surface Decision Matrix

Use this matrix before implementing any missing write surface. Every row must be decided as `implement_now`, `intentionally_unsupported`, `future_release`, `blocked_by_policy_owner`, or `requires_external_provider`.

| Area | Write Surface | Decision | Required Evidence |
| --- | --- | --- | --- |
| Shared | create/update profile | undecided | permission, CSRF, idempotency, audit, validation |
| Shared | archive/restore | undecided | lifecycle guard, reason, audit |
| Shared | block/unblock | undecided | reason, owner, downstream blocker evidence |
| Shared | duplicate review/merge | undecided | duplicate evidence, survivor/merged records, audit |
| Shared | import/apply | undecided | dry run, skipped rows, duplicate blockers, audit |
| Shared | export | undecided | row caps, filters, redaction, audit |
| Shared | legal hold/purge | undecided | retention policy, owner approval, audit |
| Shared | contact create/update | undecided | contact redaction, consent, audit |
| Shared | document attach/update | undecided | document route, scan state, redaction |
| Shared | bulk operations | undecided | preview, row caps, partial failure, idempotency, rollback, audit |
| Shared | approval queue actions | undecided | approver role, reason, before/after state, audit |
| Shared | owner/steward/review cadence updates | undecided | data owner, steward, backup owner, SLA, audit |
| Shared | portal exposure changes | undecided | external visibility profile, redaction, approval, audit |
| Shared | data repair/recovery | undecided | repair reason, source evidence, replay/rollback policy, audit |
| Shared | data retention/legal hold detail | undecided | retention window, purge eligibility, linked-record blockers, audit |
| Shared | historical snapshot writes | undecided | immutable snapshot policy, downstream consumer, audit |
| Shared | notification rule changes | undecided | recipient policy, trigger, suppression, audit |
| Shared | SLA policy changes | undecided | timer source, owner, escalation, audit |
| Shared | data classification changes | undecided | field classification, redaction/export/portal rules, owner approval |
| Shared | field-level ownership changes | undecided | field owner, steward, approver, audit |
| Shared | test/seed/sandbox data changes | undecided | environment scope, anonymization, no production pollution |
| Shared | release kill switches | undecided | scope, owner, rollback path, audit |
| Network | command center rollup | undecided | route-backed counts, freshness, blockers, no fake rows |
| Network | global search | undecided | redaction, exact-match identifiers, permission filters, audit where required |
| Network | contact and communication ledger | undecided | consent, role, verification, history redaction, audit |
| Network | risk/watchlist | undecided | risk source, owner, expiration/review, downstream blocker evidence |
| Network | address normalization/identity resolution | undecided | canonical identity, aliases, confidence, duplicate review, audit |
| Network | external identifier governance | undecided | uniqueness, masking, searchability, merge behavior, audit |
| Network | event history/timeline | undecided | immutable events, redaction, downstream impact, audit |
| Network | confidence/freshness model | undecided | source, verification state, conflict handling, stale review |
| Network | role-based views | undecided | role defaults, columns, actions, redaction |
| Network | reporting/analytics extracts | undecided | metric definition, snapshot source, redaction, export limits |
| Network | migration/backfill | undecided | backfill plan, dry run, rollback, readiness evidence |
| Network | API consumer registry | undecided | consumer owner, route/field contract, compatibility risk |
| Network | contract deprecation | undecided | deprecation window, compatibility alias, consumer signoff |
| Network | performance/scale targets | undecided | latency, row caps, pagination, indexes, slow-query thresholds |
| Network | concurrency/conflict handling | undecided | stale write, merge/import/provider conflict policy, audit |
| Network | degraded/offline mode | undecided | unavailable dependency, supported actions, fail-closed behavior |
| Network | localization/regional rules | undecided | timezone, address, phone, units, cross-border fields |
| Network | evidence retention | undecided | artifact retention window, viewer permissions, purge policy |
| Network | production support handoff | undecided | owner rota, severity, escalation, first-week monitoring |
| Customers | hierarchy/relationship updates | undecided | parent/child rules, route docs, audit |
| Customers | carrier preferences/blocked carriers | undecided | route permission, conflict handling, audit |
| Customers | communication preferences/consent | undecided | consent state, notification impact, audit |
| Customers | portal access/impersonation | undecided | security policy, audit, redaction |
| Shippers | pickup/access/commodity/packaging rules | undecided | rule validation, customer overrides, audit |
| Shippers | document requirements/load defaults | undecided | downstream load impact, audit |
| Shippers | EDI/API tender intake mapping | undecided | provider boundary, route docs, audit |
| Carriers | authority/insurance/compliance updates | undecided | verification, expiration, audit |
| Carriers | remittance/banking/payment profile | undecided | restricted redaction, approval, audit |
| Carriers | preferred/blocked customers | undecided | customer-specific restriction checks |
| Carriers | factoring/payment profile | undecided | finance handoff, redaction, audit |
| Assets | assignment/status updates | undecided | availability, load/driver/carrier links, audit |
| Assets | maintenance/shop appointment updates | undecided | work order, shop, downtime, audit |
| Assets | inspections/DVIR/incidents/damage | undecided | evidence, safety state, audit |
| Assets | telematics/geofence/reefer controls | undecided | provider boundary, command/event split, audit |
| Locations | geocode/timezone/geofence updates | undecided | provider boundary, precision redaction, audit |
| Locations | appointment/access/dock/yard rules | undecided | operational rule validation, audit |
| Locations | safety/security/commodity restrictions | undecided | restricted instructions, audit |
| Cross-Module | network task create/complete | undecided | task route, blocker state, audit |
| Cross-Module | load/new-load handoff | undecided | customer/shipper/carrier/asset/location readiness |
| Cross-Module | finance/compliance handoff | undecided | restricted values, owner, audit |
| Cross-Module | correction log | undecided | correction reason, owner, affected routes |

## Enterprise Network Controls

### Network Command Center

- Provide a route-backed Network overview for Customers, Shippers, Carriers, Assets, Locations, and cross-module relationships.
- Roll up stale records, blocked records, duplicate candidates, missing relationships, expired credentials, compliance gaps, import/export health, provider health, data quality blockers, owner queues, and safe next actions.
- Do not show synthetic health rows, hidden local counters, debug route names, or raw provider/internal errors.

### Universal Network Search

- Search across customer, shipper, carrier, asset, location, contact, address, MC/DOT, VIN/unit number, email, phone, tax/remittance identifiers, aliases, DBA names, and external/provider identifiers where supported.
- Enforce permission-filtered results, restricted redaction, exact-match handling for sensitive identifiers, stable empty/denied/degraded states, and route-documented pagination.
- Record search result source modules, freshness, redaction state, and safe navigation routes without leaking hidden matches.

### Contact And Communication Ledger

- Centralize contact roles, verified phone/email, do-not-contact, consent, escalation tree, after-hours contact, portal-visible vs internal-only contact state, communication history, delivery failures, bounce handling, opt-out, and notification audit.
- Contacts must inherit the strictest redaction policy from their owning record and relationship context.
- Communication history must never expose raw provider payloads, credentials, webhook bodies, private notes, or internal-only contact instructions.

### Address Normalization And Identity Resolution

- Define canonical address, geocode confidence, timezone confidence, duplicate address handling, alternate names, DBA names, aliases, parent-child identity, provider identifiers, and entity resolution review.
- Distinguish same entity, related entity, duplicate candidate, merged entity, alias only, and intentionally separate records.
- Identity resolution must be audited and must not automatically merge records without explicit permission, preview, survivor selection, and rollback/repair evidence.

### Network Security Boundary Tests

- Negative-path evidence must prove cross-tenant isolation, hidden search-match protection, restricted contact protection, portal exposure boundaries, provider payload redaction, support-diagnostic access control, bulk-action permission enforcement, and denied relationship traversal.
- Security tests must cover browser routes, API routes, exports, imports, search, notifications, audit/event history, support diagnostics, portal-visible fields, and cross-module consumers.
- Security failures must produce stable redacted errors without leaking record existence, tenant identifiers, provider payloads, SQL, stack traces, or restricted values.

### External Identifier Governance

- Govern MC, DOT, EIN, SCAC, VIN, trailer number, ELD/device IDs, API provider IDs, facility codes, port/rail codes, customer/vendor IDs, aliases, DBA names, and provider reference IDs.
- Define uniqueness scope, masking, searchability, exact-match behavior, export behavior, merge behavior, retention, audit, and redaction by identifier type.
- Identifier conflicts must route to duplicate/identity review or fail closed with owner-visible blockers.

### Network Event History

- Every Network record needs a permissioned timeline for profile edits, lifecycle changes, relationship changes, imports, exports, approvals, risk/watchlist changes, provider syncs, documents, contacts, communications, legal hold/purge decisions, repair/replay actions, and downstream load/finance/compliance impact.
- Event history must be immutable or append-only where required, redacted by role, filterable, export-controlled, and correlated to audit evidence.
- Timeline entries must not expose provider payloads, raw error bodies, private notes, hidden identifiers, or restricted field values to unpermissioned users.

### Confidence And Freshness

- Define record confidence states such as verified, imported, provider-synced, manually entered, stale, conflicting, needs review, expired, and blocked.
- Confidence must show source, last verified timestamp, next review date, owner, conflict reason, downstream impact, and safe next action.
- Consumers must not treat low-confidence or stale records as production-ready without explicit policy and route-documented behavior.

### Data Classification Matrix

- Classify every Network field as public, internal, confidential, restricted, regulated, support-only, portal-safe, export-safe, audit-only, or never-exposed.
- Classification must drive UI rendering, API serialization, search indexing, exports, imports, notifications, portal exposure, audit/event history, diagnostics, reporting, screenshots, and test artifacts.
- Classification changes require owner approval, route documentation, regression evidence, and redaction checks.

### Field-Level Ownership

- Define field owners, stewards, approvers, backup owners, review cadence, and escalation path for high-risk fields.
- Finance owns remittance, banking, payment profile, tax/payment identifiers, and settlement-facing fields.
- Compliance owns authority, insurance, permits, hazmat, compliance documents, restricted compliance notes, and regulatory identifiers.
- Operations owns appointment/access rules, shipper/customer instructions, asset assignment, maintenance status, location readiness, and operational restrictions.
- Security/support owns diagnostics, support notes, access boundaries, and incident/runbook fields.
- Integrations owns provider identifiers, webhook/API mappings, sync state, EDI/API tender mapping, telematics identifiers, and provider compatibility metadata.

### Contract Deprecation Policy

- Define how Network routes, response fields, event fields, export columns, search fields, report metrics, and portal-visible fields are deprecated without breaking consumers.
- Deprecation requires replacement field/route, compatibility alias where needed, consumer registry update, deprecation window, owner signoff, route docs, and targeted compatibility checks.
- Removed or deprecated fields must fail safely and must not silently change downstream Loads, Finance, Compliance, Reporting, Search, Portal, or integration behavior.

### API Consumer Registry

- Maintain a registry of internal and external consumers for each Network route, event, field group, export, report, search index, and portal contract.
- Each consumer entry must identify owner, route/field usage, permission scope, schema expectations, compatibility risk, freshness needs, redaction expectations, and fallback behavior.
- Consumer registry must be updated before contract changes, deprecations, response reshaping, field classification changes, or provider compatibility changes.

### Customers

- Account hierarchy, relationship roles, credit/margin policy handoff to Finance, lane preferences/history, carrier preferences/blocked carriers, commodity profile, restricted commodities, communication preferences/consent, portal access/impersonation, claims/service failures, scorecards/churn risk, onboarding/offboarding, SLA calendars, notification audit, customer-specific rules, and data quality.

### Shippers

- Customer-specific overrides, carrier restrictions, pickup appointment scheduling, pickup/access/commodity/packaging rules, document requirements, load defaults, EDI/API tender intake mapping, facility safety/security requirements, stale review, status lifecycle, linked customers, linked locations, and contacts.

### Carriers

- Identity verification, authority, insurance, compliance, hazmat profile, fraud risk screening, factoring/payment profile, remittance/banking verification, preferred/blocked customers, commodity restrictions, customer-specific restrictions, onboarding checklist, score/risk labels, communication templates, API subscriptions, webhook delivery history, settlement/payment links, and carrier-private data redaction.

### Assets

- Lifecycle and assignment state, maintenance and shop appointments, inspections/DVIR, incidents/damage/claims, fuel/energy tracking, permits/jurisdiction rules, lease/depreciation/accounting linkage, telematics/webhooks/geofences, reefer controls/temperature history, components/parts/tires/brakes, reservations/yard management, compliance/environmental, theft/security, disposal/retirement, and cost/accounting redaction.

### Locations

- Facility types, customer/shipper/carrier/yard/terminal/port/rail-ramp fields, geocoding/timezone, geofences, appointment/access rules, dock/yard/spot management, safety/security requirements, congestion/dwell model, detention analytics, customer/carrier-specific rules, commodity/hazmat restrictions, weather risk, map deep links, check-in/out workflows, and precise-location redaction.

### Cross-Module Integrity

- Customer to Shipper relationships.
- Customer to Carrier preferences/restrictions.
- Customer to Locations.
- Shipper to Locations.
- Carrier to Assets.
- Asset to Driver/Load/Carrier.
- Location to Loads/Appointments.
- Network records to Tasks, Documents, Compliance, Audit, Messages, Contact Log, Search, Finance, Rates, Accounting, Carrier Payments, and Reporting.
- New Load must fail closed when required customer/shipper/carrier/asset/location readiness is missing.

### Network Risk And Watchlist

- Track fraud risk, compliance risk, service risk, payment risk, restricted facilities, banned carriers, blocked customers, risky lanes, bad contact data, expired credentials, missing insurance, expired permits, invalid geocodes, stale provider sync, and pending review.
- Every watchlist item needs source, owner, severity, review date, downstream impact, dismissal/expiration rule, and audit evidence.
- Watchlist signals must drive safe blockers and next actions without exposing restricted details to unpermissioned users.

### Bulk Operations Governance

- Bulk operations require preview, explicit selection scope, row caps, permission, CSRF, idempotency, stale-write guard, partial failure handling, audit, and rollback or repair plan.
- Bulk archive, restore, block, unblock, assignment, owner/steward changes, status changes, import correction, duplicate handling, export, and portal exposure updates must never run from ambiguous filters without a visible preview.
- Partial failures must return stable row-level results with redacted error details.

### Approval Workflows

- Provide approval queues for restricted edits, merge, purge, legal hold release, carrier banking/remittance, compliance override, geocode overwrite, customer portal exposure, provider sync, bulk operations, and import apply.
- Approval routes must enforce approver permissions, separation of duties where required, reason capture, before/after evidence, expiry/cancellation rules, and audit.
- Denied or expired approvals must fail closed and keep downstream actions disabled.

### Portal Exposure Matrix

- Define internal-only, external-visible, masked, requestable, downloadable, and never-exposed fields for customer, carrier, vendor, and driver portal contexts.
- Portal exposure must cover profiles, contacts, documents, notes, instructions, compliance, remittance, asset/location data, tracking/geocode precision, provider identifiers, and support diagnostics.
- Every portal-visible field needs owner approval, redaction policy, route documentation, and regression evidence.

### Data Retention And Legal Hold Detail

- Define retention windows for profiles, contacts, notes, documents, communications, exports, imports, audit events, timelines, provider sync history, support diagnostics, portal-visible data, and search/index data.
- Purge eligibility must account for linked loads, invoices, settlements, compliance events, documents, legal holds, audits, exports, active relationships, and provider records.
- Legal hold, release hold, purge, retention extension, and retention exception decisions require approval, reason, audit, redaction, and stable blocked-state evidence.

### Network Notification Rules

- Define notification rules for expired insurance, expired permits, bad contacts, failed provider sync, stale geocode, blocked carrier/customer, missing customer relationship, duplicate candidate, import failure, export failure, approval pending, stale review overdue, legal hold blocker, purge blocker, and data repair needed.
- Notification rules must include recipient policy, escalation policy, suppression/deduplication, delivery channel, portal visibility, audit, and redaction.
- Notifications must never leak hidden record existence, restricted identifiers, private notes, provider payloads, or cross-tenant data.

### Operational SLA Dashboard

- Track SLA timers for duplicate review, contact verification, approval pending, stale-data review, compliance renewal, provider sync failure, import correction, export failure, risk review, data repair, and ownership assignment.
- SLA surfaces must show owner, backup owner, due date, escalation state, blocker, safe next action, and historical completion evidence.
- Overdue queues must be route-backed and must not rely on local browser counters.

### Historical Snapshotting

- Define immutable snapshot rules for Network data consumed by loads, invoices, settlements, rate decisions, compliance events, exports, reports, audits, portal records, and downstream integrations.
- Snapshot policy must specify which fields are copied, which fields remain live-linked, how redaction applies, and how later profile edits affect historical records.
- Historical snapshots must prevent later Network edits from rewriting operational, financial, compliance, or audit truth.

### Role-Based Views

- Define default columns, filters, actions, inspector sections, redaction levels, and safe next actions for operations, finance, compliance, admin, support, sales/account management, integrations, and portal users.
- Role-based views must avoid one overloaded master table while preserving route-backed data and consistent permission enforcement.
- Hidden columns and disabled actions must not leak restricted values or hidden capabilities.

### Network Data Contracts For Other Modules

- Freeze read/write contracts consumed by Loads, New Load, Rates, Accounting, Carrier Payments, Compliance, Documents, Dispatch, Tracking, Reporting, Search, Notifications, Messages, Contact Log, and Portal APIs.
- Contracts must define freshness, missing data behavior, blocked state behavior, redaction inheritance, stable errors, relationship IDs, pagination, sorting, and additive-only compatibility rules.
- Consumer modules must not infer unsupported Network state from labels, display text, or local-only browser state.

### Operational Ownership

- Every Network record and queue needs owner, steward, backup owner, approver, review cadence, SLA, escalation path, and stale-data policy.
- Ownership changes are write surfaces and require route docs, permission, reason where required, audit, and evidence.
- Release evidence must show who owns stale, blocked, duplicate, import, provider, compliance, and data repair queues.

### Import, Export, And Data Quality

- CSV/import templates, dry-run validation, duplicate detection, skipped row evidence, rollback/correction plan, import approval, export redaction, row caps, stale data review, data quality dashboard, data ownership labels, and source-of-truth labels.

### Migration And Backfill Strategy

- Existing Network records need backfill evidence for owners, stewards, statuses, lifecycle states, canonical identifiers, redaction flags, stale review dates, confidence states, search indexes, relationship integrity, legal hold state, portal exposure defaults, notification preferences, and audit baselines.
- Backfills require dry-run counts, skipped rows, rollback/repair policy, owner approval, targeted readiness checks, and route documentation when routes or contracts change.
- Backfills must not invent fake/demo business records or silently rewrite historical snapshots.

### Test Data And Seed Governance

- Define allowed seed records, fixtures, sandbox records, anonymized records, synthetic identifiers, test-only provider IDs, and environment-specific data.
- Test and seed data must be visibly marked, blocked from production workflows where required, excluded from production metrics unless explicitly allowed, and prevented from polluting production imports, exports, search, reporting, or provider sync.
- Production freeze evidence must prove no fake/demo Network records were added by the freeze work.

### Performance And Scale Targets

- Define Network targets for table pagination, search latency, detail load latency, export caps, import size limits, bulk operation caps, report row caps, table render limits, index requirements, provider timeout behavior, and slow-query thresholds.
- Scale targets must cover Customers, Shippers, Carriers, Assets, Locations, Network command center, search, reports, imports, exports, bulk actions, support diagnostics, and portals.
- Degraded, timeout, and too-large responses must return stable redacted errors and safe UI states.

### Concurrency And Conflict Resolution

- Define conflict behavior for simultaneous profile edits, stale writes, duplicate merges, import versus manual edits, provider sync versus user edits, approval versus record change, legal hold versus purge, bulk updates versus single-record updates, and repair/replay versus live edits.
- Conflicts must expose safe resolution choices, affected fields, current version, attempted version, owner, retry policy, and audit evidence without leaking restricted values.
- Retryable writes require idempotency where appropriate; non-retryable conflicts must fail closed.

### Offline And Provider Degraded Mode

- Define what still works when geocode, telematics, EDI/API, notification, search index, map/weather, document scan, provider sync, webhook delivery, or external portal dependencies are unavailable.
- Degraded mode must distinguish read-only fallback, cached/stale data, disabled actions, queued operations, retryable operations, and fail-closed operations.
- UI and API states must be stable, redacted, route-documented, and observable.

### Localization And Regional Rules

- Define timezone handling, units, address formats, phone formats, postal code formats, jurisdiction-specific fields, currency display, Canadian/Mexican carrier/location fields, cross-border compliance, language-ready labels, and date/time display.
- Regional behavior must be route-backed or explicitly unsupported, and must not break search, exports, imports, reports, geocoding, legal hold, snapshots, or audit history.
- Cross-border restricted fields require explicit redaction and owner signoff.

### Evidence Retention

- Define retention windows, storage location, viewer permissions, purge rules, and redaction requirements for screenshots, export files, import dry-runs, audit samples, test artifacts, DB readiness outputs, security evidence, performance evidence, freeze evidence, and owner signoffs.
- Evidence artifacts must not contain raw provider payloads, credentials, tokens, cookies, database URLs, signed URLs, SQL dumps, private notes, or unrestricted restricted data.
- Evidence retention must align with legal hold and audit requirements.

### Release Kill Switches

- Define operational switches for imports, exports, search, bulk operations, portal exposure, provider sync, notifications, risky writes, reports, support diagnostics, webhooks, and repair/replay.
- Each switch needs owner, permission, blast radius, default state, rollback behavior, audit, observability, route docs, and support-facing explanation.
- Kill switches must fail closed and must not create hidden partial-write behavior.

### Production Support Handoff

- Define owner rota, escalation paths, support severity definitions, on-call expectations, rollback authority, approval owners, known limitations, first-week monitoring checklist, customer-impact communication path, and freeze rollback decision process.
- Handoff must name business, operations, compliance/security, database, integration, support, and product owners where applicable.
- Support handoff is incomplete until runbooks, dashboards, diagnostics, owner queues, kill switches, and evidence access are confirmed.

### Support Runbook UX

- Support views must answer why a customer, shipper, carrier, asset, or location cannot be used without exposing restricted internals.
- Runbook UX must show blocker explanation, permission state, route health, last sync, related records, owner, escalation path, safe remediation, correlation id where available, and collapsed diagnostics.
- Support actions must be permissioned, audited, redacted, rate-limited where appropriate, and selected-record scoped.

### Reporting And Analytics Readiness

- Network must feed route-documented reports for active/inactive counts, growth/churn, service failures, blocked records, carrier compliance trends, asset utilization, facility dwell, data quality debt, owner SLA performance, duplicate backlog, import/export health, and provider failure trends.
- Metrics must define source routes, freshness, snapshot behavior, redaction, row caps, tenant boundaries, export behavior, and empty/degraded states.
- Analytics must not bypass Network redaction, portal exposure, historical snapshot, or tenant isolation rules.

### Privacy, Restricted Data, And Portal Exposure

- Contacts, private notes, restricted instructions, bank/remittance/tax fields, insurance documents, compliance documents, precise locations, telematics/provider data, customer-specific rules, carrier-private data, asset cost/accounting data, and support diagnostics require explicit redaction profiles.
- Customer/vendor/carrier/driver portal exposure must use external visibility profiles and must not leak internal-only data.

### Observability, Runbooks, And Signoff

- Network observability must cover route health, import failures, duplicate merge failures, permission denials, redaction decisions, stale data counts, failed exports, geocode failures, telematics/provider failures, webhook failures, data quality blockers, and legal hold/purge blockers.
- Final signoff requires business owner, operations owner, compliance/security owner, database owner, and integration owner where provider boundaries exist.

### Disaster Recovery And Data Repair

- Define support-safe repair workflows for bad imports, bad merges, orphan relationships, incorrect geocodes, stale provider sync, broken search indexing, archive/restore mistakes, legal hold mistakes, failed exports, missing audit records, and corrupted relationship state.
- Repair workflows must be permissioned, audited, idempotent where retryable, redacted, and documented with rollback/replay limits.
- Recovery evidence must include SELECT-only readiness checks where possible and explicit owner approval for destructive or irreversible repairs.

## Release Sequencing

Use this sequence when completing Network batches. Do not build later cross-module or provider-write behavior before its source module is route-backed, permissioned, and documented.

1. Foundation:
   - Network route inventory, evidence shell, UI/UX standards, permissions, redaction, stable errors, audit, and route docs.
2. Source modules:
   - Customers, Shippers, Carriers, Assets, and Locations lifecycle/write surfaces.
3. Cross-module relationships:
   - Customer/Shipper/Carrier/Asset/Location relationships, New Load handoff, Tasks, Documents, Compliance, Finance, and Search handoffs.
4. Master data governance:
   - Ownership labels, stale review, duplicate review, merge, archive, restore, legal hold, purge, seed/sandbox records, data quality, imports, and exports.
5. Enterprise control layer:
   - Network command center, universal search, contact ledger, approvals, risk/watchlist, portal exposure, ownership queues, data repair, and bulk governance.
6. Security and data trust:
   - Security boundary tests, external identifiers, data classification, field ownership, event history, confidence/freshness, retention/legal hold detail, and historical snapshots.
7. Contract governance:
   - API consumer registry, deprecation policy, field compatibility, provider compatibility, contract versioning, and consumer signoff.
8. Operational readiness:
   - Notifications, SLA dashboard, role-based views, migration/backfill, support runbooks, reporting, analytics, performance targets, conflict handling, degraded mode, evidence retention, kill switches, and production support handoff.
9. Provider boundaries:
   - Geocode, telematics, webhook/API subscriptions, EDI/API tender mapping, map/weather, fuel/telematics, and external portal exposure.
10. Data readiness:
   - Module-specific and network-wide SELECT-only DB readiness, backfill evidence, role grants, redaction safety, and blocker remediation.
11. Observability/runbooks:
   - Monitoring, support diagnostics, recovery workflows, release blockers, rollback, and owner signoff.
12. Final freeze:
   - Targeted checks, approved runtime checks if allowed, route docs, evidence docs, owner signoffs, and production-ready status.

## Production Freeze Batches

### Network Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell

Goal: establish the Network production-freeze source of truth before changing behavior.

Frontend:
- Confirm all Network browser routes are registered, reachable, and use the enterprise shell hierarchy.
- Identify route-backed UI surfaces, local-only controls, disabled controls, raw links, placeholder states, and fake/demo risks.

Backend:
- Inventory implemented Customers, Shippers, Carriers, Assets, and Locations API routes, route handlers, domain helpers, migrations, tests, scripts, and docs.
- Identify which write surfaces are implemented, stubbed, missing, or only documented.

Middleware/Permissions:
- Inventory current permissions and gaps for read, write, import, export, restricted data, support diagnostics, merge, legal hold, purge, and admin actions.
- Confirm authenticated session and company scope are required for every Network route.

Docs:
- Create or update Network freeze evidence with route inventory, API contract matrix, permission matrix, redaction matrix, audit matrix, negative-path matrix, import/export matrix, database readiness, observability, and owner signoff.
- Update `apiroutes.md` with all confirmed Network browser and API routes.

Targeted checks:
- Run targeted source/doc searches for Network route inventory.
- Run `git diff --check -- network.md apiroutes.md docs`.

Completion criteria:
- Network route inventory is documented.
- Freeze evidence document exists and names known blockers honestly.
- `apiroutes.md` records all confirmed Network routes.
- This batch is removed from `network.md`.

### Network Batch 2 - Network UI/UX Evidence And Accessibility Pass

Goal: prove Network routes follow the enterprise UI/UX hierarchy before deeper production freeze work depends on them.

Frontend:
- Verify Customers, Shippers, Carriers, Assets, and Locations use the shared Network workspace pattern.
- Confirm compact headers, summary strips, route-backed tables, filters, saved views, right inspectors, scoped actions, confirmation modals, collapsed support details, stable error states, import/export readiness, redaction labels, and no raw/debug copy.
- Confirm desktop, laptop, tablet, and narrow/mobile behavior has no incoherent overlap and preserves usable actions.
- Confirm accessibility for keyboard navigation, focus states, modal focus trap, screen-reader labels, color-independent status, and reduced motion.

Backend:
- Confirm UI state is route-backed or explicitly marked unavailable.
- Confirm denied/degraded/error states map to stable backend contracts and do not rely on fake/demo records.

Middleware/Permissions:
- Confirm redacted values and denied actions are rendered consistently based on backend permissions.
- Confirm support diagnostics remain collapsed and permissioned.

Docs:
- Update Network freeze evidence with UI/UX visual evidence, accessibility evidence, viewport coverage, runtime limitations, and unresolved blockers.
- Update `apiroutes.md` with every Network browser route and API route confirmed by the UI/UX pass.

Targeted checks:
- Run focused source checks or approved browser smoke for Network route UI patterns, responsive viewports, accessibility markers, no raw/debug copy, and route docs.
- Run `git diff --check` on touched frontend/docs files.

Completion criteria:
- Network UI/UX evidence is documented for all Network routes or blockers are explicitly owned.
- Route impact is recorded in `apiroutes.md`.
- This batch is removed from `network.md`.

### Network Batch 3 - Customers Production Freeze

Goal: freeze Customers as enterprise account master data.

Frontend:
- Confirm `/customers` and `/customers/:customer_id` have route-backed table/detail, filters, saved views, right inspector, relationship graph, restrictions, contacts, notes, portal state, communication preferences, scorecards, service failures, lane preferences, carrier restrictions, and safe next actions.

Backend:
- Confirm customer profile, hierarchy, contacts, preferences, blocked/preferred carriers, commodity rules, invoice dispute links, portal access, onboarding/offboarding, SLA calendars, service failures, claims, scorecards, imports, exports, duplicate review, archive/restore, legal hold, and purge behavior where supported.

Middleware/Permissions:
- Enforce customer read/write/export/restricted/support/import/merge/legal-hold/purge permissions.
- Redact customer-specific rules, contacts, portal/access data, finance policy links, restricted notes, and support diagnostics unless permissioned.

Docs:
- Update Network freeze evidence with Customers lifecycle, write surface, redaction, import/export, data quality, observability, and owner signoff status.
- Update `apiroutes.md` with all Customers routes touched or confirmed.

Targeted checks:
- Run focused Customers scripts/tests for route docs, permissions, lifecycle, redaction, imports, exports, duplicates, legal hold, purge, and owner signoff evidence.
- Run `git diff --check` on touched Customers files/docs.

Completion criteria:
- Customers are master-data safe, redacted, audited, route-documented, and blockers are explicit.
- This batch is removed from `network.md`.

### Network Batch 4 - Shippers Production Freeze

Goal: freeze Shippers as pickup/origin master data.

Frontend:
- Confirm `/shippers` has route-backed table, filters, saved views, right inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity/packaging rules, document requirements, load defaults, EDI/API mapping, and safe next actions.

Backend:
- Confirm shipper profile, customer overrides, carrier restrictions, pickup appointment scheduling, facility safety/security, document requirements, load defaults, stale review, imports, exports, duplicate review, archive/restore, legal hold, purge, API subscriptions, and webhook delivery history where supported.

Middleware/Permissions:
- Enforce shipper read/write/export/restricted/support/import/merge/legal-hold/purge permissions.
- Redact restricted instructions, contacts, API/webhook secrets, customer-specific overrides, facility security, provider payloads, and support diagnostics unless permissioned.

Docs:
- Update Network freeze evidence with Shippers lifecycle, write surface, redaction, import/export, data quality, observability, and owner signoff status.
- Update `apiroutes.md` with all Shippers routes touched or confirmed.

Targeted checks:
- Run focused Shippers scripts/tests for route docs, permissions, lifecycle, redaction, pickup/access rules, imports, exports, webhooks, duplicates, legal hold, purge, and owner signoff evidence.
- Run `git diff --check` on touched Shippers files/docs.

Completion criteria:
- Shippers are master-data safe, redacted, audited, route-documented, and blockers are explicit.
- This batch is removed from `network.md`.

### Network Batch 5 - Carriers Production Freeze

Goal: freeze Carriers as capacity/compliance/payment master data.

Frontend:
- Confirm `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance` have route-backed table/detail, filters, saved views, right inspector, authority, insurance, compliance, identity verification, fraud risk, payment/factoring profile, preferred/blocked customers, lanes, performance, score/risk labels, communication templates, and safe next actions.

Backend:
- Confirm carrier profile, authority, insurance, compliance, hazmat, fraud screening, factoring/payment profile, remittance/banking verification, customer-specific restrictions, onboarding, imports, exports, duplicate review, archive/restore, legal hold, purge, API subscriptions, webhook delivery history, and settlement/payment links where supported.

Middleware/Permissions:
- Enforce carrier read/write/export/restricted/support/import/merge/legal-hold/purge/payment-profile permissions.
- Redact carrier-private banking, tax, remittance, compliance, insurance, provider, payment, and support diagnostic data unless permissioned.

Docs:
- Update Network freeze evidence with Carriers lifecycle, write surface, redaction, import/export, data quality, observability, and owner signoff status.
- Update `apiroutes.md` with all Carriers routes touched or confirmed.

Targeted checks:
- Run focused Carriers scripts/tests for route docs, permissions, lifecycle, redaction, compliance, payment profile, imports, exports, webhooks, duplicates, legal hold, purge, and owner signoff evidence.
- Run `git diff --check` on touched Carriers files/docs.

Completion criteria:
- Carriers are master-data safe, redacted, audited, route-documented, and blockers are explicit.
- This batch is removed from `network.md`.

### Network Batch 6 - Assets Production Freeze

Goal: freeze Assets as equipment, maintenance, compliance, and telematics master data.

Frontend:
- Confirm `/assets`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/shop-appointments`, and `/assets/:asset_id/assignments` have route-backed table/detail, filters, saved views, right inspector, assignments, maintenance, inspections, incidents, fuel/energy, permits, telematics, components, reefer, lifecycle, and safe next actions.

Backend:
- Confirm asset profile, assignment, maintenance, shop appointments, inspections/DVIR, incidents, damage, claims, fuel/energy, permits, lease/depreciation/accounting linkage, telematics/webhooks, geofences, reefer controls/history, components/parts/tires/brakes, reservations, yard management, compliance/environmental, theft/security, disposal/retirement, imports, exports, legal hold, purge, and provider boundaries where supported.

Middleware/Permissions:
- Enforce asset read/write/export/restricted/support/import/merge/legal-hold/purge/telematics/cost permissions.
- Redact precise location, telematics/provider data, cost/accounting, maintenance private notes, claim data, security data, and support diagnostics unless permissioned.

Docs:
- Update Network freeze evidence with Assets lifecycle, write surface, redaction, import/export, data quality, observability, and owner signoff status.
- Update `apiroutes.md` with all Assets routes touched or confirmed.

Targeted checks:
- Run focused Assets scripts/tests for route docs, permissions, lifecycle, redaction, maintenance, inspections, telematics, imports, exports, legal hold, purge, and owner signoff evidence.
- Run `git diff --check` on touched Assets files/docs.

Completion criteria:
- Assets are master-data safe, redacted, audited, route-documented, and blockers are explicit.
- This batch is removed from `network.md`.

### Network Batch 7 - Locations Production Freeze

Goal: freeze Locations as facility, geocode, appointment, and operational rule master data.

Frontend:
- Confirm `/locations` and `/locations/:location_id` have route-backed table/detail, filters, saved views, right inspector, geocode/timezone, geofence, appointment/access rules, dock/yard/spot management, safety/security, detention/dwell, weather risk, map links, check-in/out, and safe next actions.

Backend:
- Confirm location profile, facility type, customer/shipper/carrier links, port/rail/yard/terminal fields, geocode/timezone provider boundary, geofence, appointment rules, access rules, safety/security, commodity/hazmat restrictions, customer/carrier-specific rules, congestion/dwell, detention analytics, weather, map links, check-in/out, imports, exports, duplicate review, archive/restore, legal hold, purge, API subscriptions, and webhook delivery history where supported.

Middleware/Permissions:
- Enforce location read/write/export/restricted/support/import/merge/legal-hold/purge/geocode permissions.
- Redact precise location, restricted instructions, facility security, customer/carrier-specific rules, provider data, and support diagnostics unless permissioned.

Docs:
- Update Network freeze evidence with Locations lifecycle, write surface, redaction, import/export, data quality, observability, and owner signoff status.
- Update `apiroutes.md` with all Locations routes touched or confirmed.

Targeted checks:
- Run focused Locations scripts/tests for route docs, permissions, lifecycle, redaction, geocode, appointments, imports, exports, legal hold, purge, and owner signoff evidence.
- Run `git diff --check` on touched Locations files/docs.

Completion criteria:
- Locations are master-data safe, redacted, audited, route-documented, and blockers are explicit.
- This batch is removed from `network.md`.

### Network Batch 8 - Cross-Module Relationships And New Load Readiness

Goal: prove Network records safely drive operational workflows.

Frontend:
- Surface relationship blockers and safe next actions from route-backed data only.
- Link Customers, Shippers, Carriers, Assets, Locations, Loads, New Load, Tasks, Documents, Compliance, Finance, Search, Messages, and Contact Log through safe browser routes.

Backend:
- Validate customer to shipper, customer to carrier, customer to location, shipper to location, carrier to asset, asset to driver/load/carrier, location to loads/appointments, and network to tasks/documents/compliance/finance/search relationships.
- Ensure New Load fails closed when required customer/shipper/carrier/asset/location readiness is missing.
- Block duplicate writes, orphan relationships, unsupported reverse mutations, and cross-company leakage.

Middleware/Permissions:
- Preserve the strictest redaction policy when data crosses module boundaries.
- Audit cross-module handoff, relationship blockers, correction paths, and denied handoffs.

Docs:
- Update Network freeze evidence with cross-module dependency map, readiness matrix, drift blockers, correction paths, and owner signoff requirements.
- Update `apiroutes.md` with all cross-module routes touched or confirmed.

Targeted checks:
- Run focused source/tests/scripts for cross-module route docs, New Load readiness, relationship blockers, redaction, audit, and no duplicate writes.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network handoffs are route-backed, reconciled or explicitly blocked, redacted, audited, and documented.
- This batch is removed from `network.md`.

### Network Batch 9 - Unified Network Permissions, Redaction, And Audit Matrix

Goal: create one Network-wide permission and restricted data contract.

Frontend:
- Ensure denied actions and restricted values render consistently across Customers, Shippers, Carriers, Assets, and Locations.
- Keep support details collapsed and support-safe.

Backend:
- Confirm route guards for network read/write/import/export/restricted/support/admin/merge/legal-hold/purge variants across all Network modules.
- Confirm stable errors for authentication, company scope, permission denial, CSRF failure, idempotency conflict, stale conflict, validation failure, database unavailable, audit failure, import failure, export failure, geocode/provider failure, and rate-limit failure.

Middleware/Permissions:
- Define and document the unified Network permissions matrix across Customers, Shippers, Carriers, Assets, Locations, imports, exports, support diagnostics, legal hold, purge, merge, and provider actions.
- Ensure audit evidence includes actor, company, route, operation, subject, reason where required, before/after state where safe, redaction state, idempotency key where relevant, and correlation id where available.

Docs:
- Update Network freeze evidence with unified permission, redaction, stable-error, rate-limit, and audit matrices.
- Update `apiroutes.md` with middleware/guard impact for every Network module touched or confirmed.

Targeted checks:
- Run focused permission/redaction/audit source checks or tests for all Network modules.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network-wide permissions, redaction, audit, and stable errors are explicit and documented.
- This batch is removed from `network.md`.

### Network Batch 10 - Import, Export, Data Quality, And Master Data Governance

Goal: freeze data movement and quality controls for Network master data.

Frontend:
- Surface import validation, dry-run results, skipped rows, duplicate blockers, stale review, ownership labels, source labels, data quality signals, export readiness, and safe correction paths through route-backed views.

Backend:
- Confirm import templates, row caps, dry-run validation, approval, apply, rollback/correction, duplicate handling, skipped-row evidence, export row caps, export redaction, stale review, data ownership, seed/sandbox labels, archive/restore, legal hold, purge, and data quality contracts.

Middleware/Permissions:
- Import apply, export, duplicate merge, legal hold, purge, and correction routes require permission, CSRF, idempotency where retryable, audit, redaction, and tenant isolation.

Docs:
- Update Network freeze evidence with import governance, export controls, data quality, master data governance, redaction, and owner signoff matrices.
- Update `apiroutes.md` with every import/export/data-quality route touched or confirmed.

Targeted checks:
- Run focused checks for import dry-runs, duplicate handling, rollback/correction policy, export redaction, data quality blockers, legal hold, purge, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Import, export, data quality, and master data governance controls are route-owned or explicitly unsupported, redacted, audited, and documented.
- This batch is removed from `network.md`.

### Network Batch 11 - Provider Boundaries, API Versioning, Privacy, And Support Diagnostics

Goal: freeze Network provider integrations, API contracts, privacy policy, diagnostics, and compatibility.

Frontend:
- Confirm Network UI tolerates additive contract metadata, stable error envelopes, redacted fields, unavailable sections, and versioned export/download responses.
- Keep support diagnostics collapsed and support-safe.

Backend:
- Define or confirm Network contract versions for Customers, Shippers, Carriers, Assets, Locations, and cross-module relationships.
- Confirm additive-only response rules, deprecated field handling, compatibility aliases, pagination, idempotency behavior, export format stability, stable error codes, API subscriptions, webhook delivery history, geocode/telematics/provider boundaries, and support diagnostics.

Middleware/Permissions:
- Privacy and restricted data policy applies to UI, APIs, logs, audit, exports, imports, notifications, diagnostics, screenshots, and test artifacts.
- Diagnostic access is permissioned, audited, and rate-limited where appropriate.

Docs:
- Update Network freeze evidence with API versioning, backwards compatibility, privacy, provider boundaries, diagnostics, and owner signoff matrices.
- Update `apiroutes.md` with versioning/diagnostics/provider route impact.

Targeted checks:
- Run focused checks for contract metadata, compatibility, stable errors, privacy redaction, diagnostics redaction, provider fail-closed behavior, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Network API contracts, privacy policy, provider boundaries, diagnostics, and compatibility are explicit, safe, and documented.
- This batch is removed from `network.md`.

### Network Batch 12 - Network Command Center And Universal Search

Goal: freeze the Network command center and global search as enterprise navigation and health surfaces.

Frontend:
- Confirm `/network` and `/network/search` are registered, permissioned, and follow the enterprise shell hierarchy.
- Surface route-backed rollups for stale records, blocked records, duplicate candidates, missing relationships, expired credentials, compliance gaps, import/export health, provider health, data quality blockers, owner queues, and safe next actions.
- Search customer, shipper, carrier, asset, location, contact, address, MC/DOT, VIN/unit number, email, phone, aliases, DBA names, and supported external identifiers with no hidden local-only result state.
- Confirm empty, denied, degraded, restricted, loading, and no-result states are stable and do not leak hidden matches.

Backend:
- Confirm or implement only required command-center summary and universal-search routes for the current scope.
- Enforce route-backed pagination, sorting, source-module labels, freshness, redaction state, and stable error envelopes.
- Sensitive exact-match identifiers must not expose existence across tenant or permission boundaries.

Middleware/Permissions:
- Require authenticated company scope for all command-center and search routes.
- Apply strictest module redaction to search results, summary drilldowns, and cross-module navigation.
- Audit sensitive identifier search where policy requires it.

Docs:
- Update Network freeze evidence with command-center and search contracts, redaction behavior, stale/degraded states, route impact, and owner signoff.
- Update `apiroutes.md` with every command-center and search browser/API route touched or confirmed.

Targeted checks:
- Run focused source/tests/scripts for route registration, permission-filtered search, redaction, stable empty/denied/degraded states, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network command center and universal search are route-backed, redacted, permissioned, documented, and free of fake/local-only rows.
- This batch is removed from `network.md`.

### Network Batch 13 - Contact Ledger, Communication History, And Portal Exposure

Goal: freeze Network contacts, communication history, consent, and external visibility.

Frontend:
- Confirm `/network/contacts` or module-scoped contact surfaces expose contact roles, verified phone/email, do-not-contact, consent, escalation tree, after-hours contacts, portal-visible state, internal-only state, communication history, bounce/failure states, and safe next actions.
- Confirm portal exposure views show internal-only, external-visible, masked, requestable, downloadable, and never-exposed field decisions without raw/debug/provider copy.

Backend:
- Confirm contact, consent, communication history, notification audit, delivery failure, portal visibility, and external exposure contracts for Network modules where supported.
- Provider payloads, webhook bodies, raw email/SMS payloads, credentials, private notes, and internal-only instructions must not leak.

Middleware/Permissions:
- Enforce contact read/write/restricted/export/support/portal-exposure permissions.
- Portal exposure changes require CSRF, idempotency where retryable, stale-write guard, approval where required, audit, and strict redaction.

Docs:
- Update Network freeze evidence with contact ownership, consent, communication ledger, portal exposure matrix, notification audit, and redaction status.
- Update `apiroutes.md` with every contact, communication, notification, and portal exposure route touched or confirmed.

Targeted checks:
- Run focused checks for contact redaction, consent, portal visibility, communication history, notification failures, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Contacts, communications, and portal exposure are permissioned, redacted, audited, route-documented, and owner-approved or explicitly blocked.
- This batch is removed from `network.md`.

### Network Batch 14 - Address Normalization, Identity Resolution, And Duplicate Governance

Goal: freeze canonical identity, address normalization, alias handling, and duplicate review.

Frontend:
- Surface canonical address, geocode confidence, timezone confidence, alternate names, DBA names, aliases, duplicate candidates, same-entity decisions, related-entity decisions, merged entities, and intentionally separate records through route-backed views.
- Duplicate/merge actions must show preview, survivor record, affected relationships, blocked downstream impact, reason, and rollback/repair limits.

Backend:
- Confirm canonical identity, address normalization, alias, duplicate review, merge, unmerge/repair where supported, geocode confidence, and entity-resolution routes.
- Prevent automatic merges without explicit permission, preview, survivor selection, reason, audit, and route documentation.

Middleware/Permissions:
- Enforce merge, duplicate-review, geocode, restricted, support, and data-repair permissions.
- Audit identity decisions, address overwrites, geocode overwrites, merge attempts, denied merges, and repair actions.

Docs:
- Update Network freeze evidence with identity-resolution rules, duplicate policy, merge/repair policy, address normalization, provider boundaries, and owner signoff.
- Update `apiroutes.md` with every identity, address, duplicate, merge, and repair route touched or confirmed.

Targeted checks:
- Run focused checks for duplicate matching, merge guards, address/geocode redaction, audit, stale conflicts, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Identity and duplicate governance is route-owned, audited, reversible where supported, blocked where unsafe, and documented.
- This batch is removed from `network.md`.

### Network Batch 15 - Risk Watchlist, Approvals, Bulk Operations, And Ownership Queues

Goal: freeze Network risk controls and high-impact operations.

Frontend:
- Confirm `/network/risk`, `/network/approvals`, and ownership/data-quality queue surfaces show risk source, severity, owner, review date, downstream impact, approval state, bulk preview, partial failure results, and safe next actions.
- Bulk actions must require explicit selected rows, visible preview, row caps, confirmation, and stable row-level outcomes.

Backend:
- Confirm or implement only required risk/watchlist, approval queue, owner/steward, review cadence, bulk preview, bulk apply, partial failure, and rollback/repair contracts.
- Watchlist items must include source, owner, severity, review date, dismissal/expiration rules, downstream blocker evidence, and audit.

Middleware/Permissions:
- Bulk operations, approvals, ownership changes, legal hold release, purge, compliance override, remittance/banking approval, geocode overwrite, provider sync, and import apply require permission, CSRF, idempotency, stale-write guard, reason where required, audit, and redaction.
- Enforce separation of duties where required by policy.

Docs:
- Update Network freeze evidence with risk/watchlist, approval workflow, bulk governance, ownership queues, steward/backup owner, review SLA, and escalation status.
- Update `apiroutes.md` with every risk, approval, ownership, and bulk route touched or confirmed.

Targeted checks:
- Run focused checks for bulk preview/apply, row caps, partial failures, approval permissions, ownership changes, audit, redaction, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Risk, approvals, bulk operations, and ownership queues are controlled, audited, redacted, documented, and owner-approved or blocked.
- This batch is removed from `network.md`.

### Network Batch 16 - Consumer Contracts For Operations, Finance, Compliance, Search, Reporting, And Portals

Goal: freeze how Network data is consumed by the rest of the enterprise product.

Frontend:
- Confirm Network-linked routes in Loads, New Load, Rates, Accounting, Carrier Payments, Compliance, Documents, Dispatch, Tracking, Reporting, Search, Notifications, Messages, Contact Log, and portals use safe route-backed navigation and do not infer unsupported state from labels or local-only UI.

Backend:
- Confirm consumer contracts define freshness, missing data behavior, blocked state behavior, redaction inheritance, stable errors, relationship IDs, pagination, sorting, and additive-only compatibility rules.
- New Load and operational routes must fail closed when required Network readiness is missing.

Middleware/Permissions:
- Apply strictest redaction when Network data crosses module boundaries.
- Audit cross-module handoff, denied handoff, missing-readiness blockers, correction paths, and unsupported reverse mutations.

Docs:
- Update Network freeze evidence with consumer contract matrix, downstream dependency map, blocked-state behavior, redaction inheritance, and owner signoff.
- Update `apiroutes.md` with every consumer browser/API route touched or confirmed.

Targeted checks:
- Run focused checks for Network consumer contracts, cross-module permissions, fail-closed behavior, redaction inheritance, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network consumer contracts are documented, fail closed, preserve tenant boundaries, and cannot drift silently.
- This batch is removed from `network.md`.

### Network Batch 17 - Data Repair, Disaster Recovery, And Search/Provider Replay

Goal: freeze support-safe recovery paths for Network data damage or provider drift.

Frontend:
- Keep repair/recovery actions support-safe, permissioned, selected-record scoped, and confirmation-backed.
- Show repair eligibility, evidence source, owner approval, affected relationships, replay/rollback limits, and stable outcomes without raw internals.

Backend:
- Confirm repair workflows for bad imports, bad merges, orphan relationships, incorrect geocodes, stale provider sync, broken search indexing, archive/restore mistakes, legal hold mistakes, failed exports, missing audit records, and corrupted relationship state where supported.
- Unsupported repairs must fail closed with stable errors, route docs, and owner-visible blockers.

Middleware/Permissions:
- Repair and replay routes require support/admin permissions, CSRF, idempotency where retryable, tenant isolation, audit, reason, redaction, and rate limits where appropriate.
- Destructive or irreversible repairs require explicit owner approval.

Docs:
- Update Network freeze evidence with disaster recovery, repair/replay contracts, rollback limits, owner approvals, database readiness impact, and runbook links.
- Update `apiroutes.md` with every repair, replay, rebuild, recovery, and diagnostics route touched or confirmed.

Targeted checks:
- Run focused checks for repair route guards, idempotency, audit, redaction, stable errors, SELECT-only readiness evidence, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network data repair and disaster recovery are support-safe, permissioned, audited, documented, and blocked where unsafe.
- This batch is removed from `network.md`.

### Network Batch 18 - Security Boundary Tests And External Identifier Governance

Goal: prove Network security boundaries and identifier handling before final freeze.

Frontend:
- Confirm search, detail, export, portal, support, and cross-module screens do not reveal hidden matches, restricted identifiers, provider payloads, tenant data, private notes, or support-only diagnostics.
- Confirm MC, DOT, EIN, SCAC, VIN, trailer number, ELD/device IDs, API provider IDs, facility codes, port/rail codes, customer/vendor IDs, aliases, and DBA names render with correct masking and search behavior.

Backend:
- Confirm identifier uniqueness scope, conflict handling, exact-match search, merge behavior, export behavior, retention, and audit per identifier type.
- Add or confirm targeted negative-path checks for cross-tenant access, restricted contact access, portal exposure, provider payload leakage, bulk permission bypass, hidden search matches, and diagnostic access.

Middleware/Permissions:
- Enforce strict tenant isolation, restricted redaction, route permission, support diagnostic permission, portal exposure policy, and stable redacted errors across Network identifier and search routes.
- Audit sensitive identifier access where policy requires it.

Docs:
- Update Network freeze evidence with security boundary matrix, identifier governance matrix, negative-path results, redaction policy, and route impact.
- Update `apiroutes.md` with every security, identifier, search, portal, export, support, and diagnostic route touched or confirmed.

Targeted checks:
- Run focused negative-path security checks for Network routes only.
- Run focused identifier/redaction/source checks and `git diff --check` on touched files/docs.

Completion criteria:
- Security boundaries and external identifier governance are tested, documented, redacted, and fail closed.
- This batch is removed from `network.md`.

### Network Batch 19 - Event History, Confidence/Freshness, Retention, And Historical Snapshots

Goal: freeze Network trust history and historical truth.

Frontend:
- Surface permissioned record timelines for profile edits, lifecycle changes, relationships, imports, exports, approvals, risk changes, provider sync, documents, contacts, communications, legal hold/purge, repair/replay, and downstream impacts.
- Show confidence/freshness state, source, last verified timestamp, next review date, conflict reason, stale state, and safe next action.
- Show historical snapshot status where Network data is consumed by loads, invoices, settlements, rate decisions, compliance events, exports, reports, audits, portals, and integrations.

Backend:
- Confirm append-only or immutable event history where required, confidence/freshness contracts, retention windows, purge eligibility, legal hold blockers, snapshot write/read contracts, and stale/conflict behavior.
- Prevent later profile edits from silently rewriting operational, financial, compliance, export, portal, or audit history.

Middleware/Permissions:
- Event history, snapshots, retention, legal hold, release hold, and purge routes require permission, redaction, reason/approval where required, tenant isolation, and audit.
- Timeline and snapshot data must inherit strictest downstream redaction rules.

Docs:
- Update Network freeze evidence with event history, confidence/freshness, retention, legal hold, purge, and snapshot matrices.
- Update `apiroutes.md` with every event, timeline, freshness, retention, legal hold, purge, and snapshot route touched or confirmed.

Targeted checks:
- Run focused checks for timeline redaction, confidence states, stale/conflict behavior, retention blockers, snapshot immutability, audit, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network trust history is route-backed, redacted, auditable, and preserves historical truth.
- This batch is removed from `network.md`.

### Network Batch 20 - Notification Rules, SLA Dashboard, And Role-Based Views

Goal: freeze Network operational queues and role-specific enterprise UX.

Frontend:
- Confirm notification and SLA surfaces show expired insurance, expired permits, bad contacts, failed provider sync, stale geocode, blocked customer/carrier, missing relationships, duplicate candidates, import/export failures, pending approvals, stale reviews, legal hold blockers, purge blockers, and data repair needs.
- Confirm operations, finance, compliance, admin, support, sales/account management, integrations, and portal views have role-appropriate columns, filters, actions, inspector sections, redaction, and safe next actions.

Backend:
- Confirm notification trigger, recipient, suppression/deduplication, escalation, delivery channel, portal visibility, SLA timer, owner, backup owner, due date, blocker, and completion contracts.
- Confirm role view metadata or contracts are route-backed where applicable and do not rely on local-only UI.

Middleware/Permissions:
- Notification rules, SLA policy changes, role view changes, and queue actions require permission, tenant isolation, audit, redaction, and stable errors.
- Notifications must not leak hidden records, restricted identifiers, private notes, provider payloads, or cross-tenant data.

Docs:
- Update Network freeze evidence with notification matrix, SLA matrix, role-view matrix, owner/escalation coverage, and route impact.
- Update `apiroutes.md` with every notification, SLA, queue, and role-view route touched or confirmed.

Targeted checks:
- Run focused checks for notification redaction, SLA timers, role defaults, denied actions, queue ownership, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network notifications, SLA queues, and role-based views are route-backed, permissioned, redacted, and documented.
- This batch is removed from `network.md`.

### Network Batch 21 - Migration, Backfill, And Data Readiness Baselines

Goal: freeze how existing Network records are upgraded into production-ready enterprise data.

Frontend:
- Surface backfill/readiness blockers only through support-safe route-backed evidence and owner queues.
- Do not expose raw migration internals, SQL, stack traces, database URLs, debug labels, or fake remediation rows.

Backend:
- Add or confirm targeted dry-run/readiness checks for owners, stewards, statuses, lifecycle states, canonical identifiers, redaction flags, stale review dates, confidence states, search indexes, relationship integrity, legal hold state, portal exposure defaults, notification preferences, and audit baselines.
- Backfills must record dry-run counts, skipped rows, rollback/repair policy, owner approval, and targeted readiness evidence.

Middleware/Permissions:
- Backfill and readiness diagnostics require support/admin permission, tenant isolation, audit, redaction, stable errors, and owner approval for mutating remediation.
- Backfills must not invent fake/demo business records or silently rewrite historical snapshots.

Docs:
- Update Network freeze evidence with migration/backfill plan, dry-run results, blocker owners, rollback/repair policy, and route impact.
- Update `apiroutes.md` with every migration/readiness/backfill/support route touched or confirmed.

Targeted checks:
- Run focused migration/readiness scripts only for Network scope.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Existing Network data has an owner-approved readiness and backfill path with blockers documented.
- This batch is removed from `network.md`.

### Network Batch 22 - Support Runbook UX And Safe Diagnostics

Goal: freeze support-safe workflows for explaining and remediating Network blockers.

Frontend:
- Support UX must answer why a customer, shipper, carrier, asset, or location cannot be used without exposing restricted internals.
- Show blocker explanation, permission state, route health, last sync, related records, owner, escalation path, safe remediation, correlation id where available, and collapsed diagnostics.

Backend:
- Confirm support diagnostics, blocker explanation, route health, last sync, remediation owner, correlation id, provider state, and related-record contracts.
- Unsupported diagnostics must fail closed with stable redacted errors.

Middleware/Permissions:
- Support views and actions require support/admin permissions, tenant isolation, audit, redaction, rate limits where appropriate, and selected-record scope.
- Support diagnostics must not expose raw SQL, stack traces, provider payloads, credentials, tokens, cookies, signed URLs, database URLs, private notes, or restricted values.

Docs:
- Update Network freeze evidence with support runbook UX, diagnostic redaction, blocker explanation matrix, remediation ownership, and route impact.
- Update `apiroutes.md` with every support/runbook/diagnostic route touched or confirmed.

Targeted checks:
- Run focused checks for support permissions, diagnostic redaction, stable errors, blocker explanations, route docs, and collapsed UI state.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Support runbook UX is permissioned, redacted, useful, route-backed, and documented.
- This batch is removed from `network.md`.

### Network Batch 23 - Reporting And Analytics Readiness

Goal: freeze Network reporting and analytics contracts without bypassing production safeguards.

Frontend:
- Confirm reporting views or linked reports expose active/inactive counts, growth/churn, service failures, blocked records, carrier compliance trends, asset utilization, facility dwell, data quality debt, owner SLA performance, duplicate backlog, import/export health, and provider failure trends where supported.
- Empty, degraded, denied, redacted, and unavailable reporting states must be stable and support-safe.

Backend:
- Define metric source routes, freshness, snapshot behavior, tenant boundaries, row caps, filters, pagination, export behavior, redaction, and stable errors.
- Analytics must not bypass Network redaction, portal exposure, historical snapshot, or tenant isolation rules.

Middleware/Permissions:
- Reporting and analytics routes require authenticated company scope, report permission, export permission where applicable, redaction, audit where required, and row caps.

Docs:
- Update Network freeze evidence with reporting/analytics metric matrix, source route map, snapshot policy, redaction policy, export limits, and owner signoff.
- Update `apiroutes.md` with every reporting/analytics/export route touched or confirmed.

Targeted checks:
- Run focused checks for report route docs, redaction, row caps, tenant isolation, snapshot consistency, stable errors, and export controls.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network reporting and analytics are route-documented, redacted, snapshot-aware, and production-safe.
- This batch is removed from `network.md`.

### Network Batch 24 - Data Classification, Field Ownership, Test Data, And Evidence Retention

Goal: freeze field-level governance and evidence hygiene for Network production data.

Frontend:
- Confirm classified fields render according to public, internal, confidential, restricted, regulated, support-only, portal-safe, export-safe, audit-only, or never-exposed rules.
- Confirm field ownership and steward metadata are visible only where appropriate and do not clutter operational views.
- Confirm test, seed, sandbox, anonymized, and production records are distinguishable where surfaced and cannot be confused in production workflows.

Backend:
- Confirm field classification drives API serialization, search indexing, exports, imports, notifications, portal exposure, event history, diagnostics, reporting, screenshots, and test artifacts.
- Confirm field-level owners for finance, compliance, operations, security/support, and integrations-owned fields.
- Confirm seed/test/sandbox/anonymized record governance and no fake/demo business record pollution.
- Confirm evidence retention rules for screenshots, exports, dry-runs, audit samples, tests, DB readiness, security evidence, freeze evidence, and owner signoffs.

Middleware/Permissions:
- Classification and field ownership changes require permission, approval where required, CSRF, idempotency where retryable, audit, redaction, and tenant isolation.
- Evidence viewers must be permissioned and evidence artifacts must not leak raw provider payloads, credentials, tokens, database URLs, SQL dumps, private notes, or restricted values.

Docs:
- Update Network freeze evidence with data classification matrix, field owner matrix, test/seed governance, evidence retention policy, and owner signoff.
- Update `apiroutes.md` with every classification, ownership, evidence, seed/test, export, import, search, portal, diagnostic, and report route touched or confirmed.

Targeted checks:
- Run focused checks for classification/redaction, field owner coverage, seed/test record safeguards, evidence retention, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network field classification, ownership, seed/test governance, and evidence retention are explicit, route-documented, redacted, and owner-approved.
- This batch is removed from `network.md`.

### Network Batch 25 - API Consumer Registry And Contract Deprecation

Goal: freeze Network contract governance for internal and external consumers.

Frontend:
- Confirm UI tolerates deprecated fields, compatibility aliases, additive metadata, unavailable sections, and stable degraded states without raw/debug copy.
- Confirm browser routes that consume Network contracts are listed with owner and compatibility risk where applicable.

Backend:
- Create or update the API consumer registry for Network routes, events, field groups, exports, reports, search indexes, portal contracts, and integration contracts.
- Confirm deprecation policy for routes, response fields, event fields, export columns, search fields, report metrics, and portal-visible fields.
- Deprecations require replacement field/route, compatibility alias where needed, owner signoff, deprecation window, route docs, and targeted compatibility checks.

Middleware/Permissions:
- Contract changes must preserve permission scope, tenant boundaries, redaction behavior, stable errors, and additive-only compatibility where promised.
- Consumer registry updates and contract deprecations require audit evidence and owner approval where required.

Docs:
- Update Network freeze evidence with API consumer registry, deprecation policy, compatibility matrix, consumer owner list, and signoff status.
- Update `apiroutes.md` with every consumer, contract, deprecation, compatibility, export, report, search, portal, and integration route touched or confirmed.

Targeted checks:
- Run focused checks for contract metadata, compatibility aliases, deprecated field handling, consumer registry coverage, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network contracts can change safely with consumer visibility, documented deprecation windows, and compatibility evidence.
- This batch is removed from `network.md`.

### Network Batch 26 - Performance, Scale, Concurrency, And Conflict Resolution

Goal: freeze Network behavior under production volume and concurrent edits.

Frontend:
- Confirm tables, search, exports, imports, reports, command center, bulk operations, support diagnostics, and portals show stable loading, too-large, timeout, conflict, partial failure, and retry states.
- Confirm conflict resolution views expose safe field-level conflict details, current version, attempted version, owner, retry policy, and next action without leaking restricted values.

Backend:
- Define or confirm pagination limits, search latency targets, detail load targets, export caps, import size limits, bulk caps, report caps, table render limits, index requirements, provider timeout behavior, and slow-query thresholds.
- Define conflict behavior for simultaneous edits, stale writes, duplicate merges, import versus manual edits, provider sync versus user edits, approval versus record change, legal hold versus purge, bulk versus single-record updates, and repair/replay versus live edits.

Middleware/Permissions:
- Retryable writes require idempotency where appropriate, stale-write guards, audit, tenant isolation, redaction, and stable conflict errors.
- Too-large, timeout, and slow-query states must not expose internals.

Docs:
- Update Network freeze evidence with performance/scale targets, concurrency matrix, conflict policy, row caps, timeout behavior, and owner signoff.
- Update `apiroutes.md` with every performance-sensitive, conflict, import, export, bulk, report, search, and support route touched or confirmed.

Targeted checks:
- Run focused checks for pagination caps, row caps, stale conflict handling, idempotency, partial failure behavior, timeout/degraded states, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network has documented production scale targets and safe conflict behavior across high-risk write surfaces.
- This batch is removed from `network.md`.

### Network Batch 27 - Offline/Provider Degraded Mode, Localization, And Regional Rules

Goal: freeze Network behavior when dependencies degrade and when regional data rules apply.

Frontend:
- Confirm geocode, telematics, EDI/API, notification, search index, map/weather, document scan, provider sync, webhook delivery, and portal degraded states are clear, stable, redacted, and actionable.
- Confirm timezone, units, address, phone, postal code, currency, date/time, Canadian/Mexican carrier/location fields, cross-border compliance, and language-ready labels render without overlap or ambiguity.

Backend:
- Define read-only fallback, cached/stale data, disabled actions, queued operations, retryable operations, fail-closed operations, provider timeout behavior, and regional validation rules.
- Confirm regional behavior does not break search, exports, imports, reports, geocoding, legal hold, snapshots, audit, or route docs.

Middleware/Permissions:
- Degraded and regional routes must preserve tenant boundaries, redaction, permission checks, stable errors, audit where required, and support-safe diagnostics.
- Cross-border restricted fields require explicit redaction and owner signoff.

Docs:
- Update Network freeze evidence with degraded-mode matrix, dependency availability rules, localization/regional matrix, cross-border compliance notes, and route impact.
- Update `apiroutes.md` with every degraded/provider/regional route touched or confirmed.

Targeted checks:
- Run focused checks for provider unavailable states, cached/stale behavior, fail-closed actions, regional formatting/validation, redaction, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network fails safely under provider degradation and handles regional data explicitly.
- This batch is removed from `network.md`.

### Network Batch 28 - Release Kill Switches And Production Support Handoff

Goal: freeze operational control and support ownership for Network production launch.

Frontend:
- Confirm kill-switch-disabled states are visible, support-safe, scoped, and do not look like broken UI.
- Confirm support handoff surfaces show owner rota, escalation path, severity, rollback authority, known limitations, first-week monitoring checklist, and safe support links where applicable.

Backend:
- Define operational switches for imports, exports, search, bulk operations, portal exposure, provider sync, notifications, risky writes, reports, support diagnostics, webhooks, and repair/replay.
- Each switch needs owner, permission, blast radius, default state, rollback behavior, audit, observability, route docs, and support-facing explanation.
- Define production support handoff with business, operations, compliance/security, database, integration, support, and product owners.

Middleware/Permissions:
- Kill switches and handoff-admin actions require permission, tenant isolation, audit, stable errors, and fail-closed behavior.
- Kill switches must not create hidden partial writes or untracked state drift.

Docs:
- Update Network freeze evidence with kill-switch matrix, production support handoff, owner rota, severity definitions, escalation paths, rollback authority, known limitations, first-week monitoring, and signoff.
- Update `apiroutes.md` with every kill-switch, support, diagnostics, provider, import, export, search, bulk, notification, report, webhook, and repair route touched or confirmed.

Targeted checks:
- Run focused checks for kill-switch behavior, disabled UI states, audit, observability hooks where available, support handoff evidence, stable errors, and route docs.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Network has owner-approved operational switches, support handoff, launch monitoring, and rollback authority.
- This batch is removed from `network.md`.

### Network Batch 29 - Database Readiness, Observability, Runbooks, And Final Owner Signoff

Goal: close enterprise Network production confidence.

Frontend:
- Confirm all Network browser routes have no unresolved visual, route, or accessibility blockers under allowed targeted checks.
- Confirm support/diagnostic details are collapsed, support-safe, and permissioned.

Backend:
- Add or update a SELECT-only network-wide readiness script.
- Check migration/table presence for Customers, Shippers, Carriers, Assets, Locations, idempotency, audit, exports, imports, role grants, provider state, legal hold, and data quality.
- Check duplicate records, orphan relationships, bad status values, invalid dates, missing required links, missing role grants, cross-company leakage, unsupported provider values, and restricted-field redaction safety.
- Confirm no unresolved API, lifecycle, audit, redaction, import/export, support, database readiness, cross-module relationship, provider, or data integrity blockers remain.
- If real observability is required, wire or confirm counters/timers for route health, slow queries, failed imports, failed exports, permission denials, redaction decisions, stale conflicts, idempotency conflicts, audit write failures, duplicate records, merge failures, provider failures, and data quality blockers.

Middleware/Permissions:
- Confirm final permission matrix, support diagnostics, rate limits, CSRF, idempotency, tenant isolation, stable errors, and restricted redaction across all Network modules.

Docs:
- Update Network freeze evidence with final browser evidence, API evidence, DB readiness evidence, observability decision, negative-path evidence, import/export evidence, cross-module relationship evidence, provider boundary evidence, and owner signoffs.
- Update `apiroutes.md` with final Network route impact.
- Record exact commands/results for any explicitly approved compile/runtime checks.

Targeted checks:
- Run Network freeze evidence script if available.
- Run `git diff --check -- network.md apiroutes.md docs`.
- Run any additional explicitly approved targeted checks only.

Completion criteria:
- Network freeze evidence has final status and owner signoffs for business, operations, compliance/security, database, and integration owners where required.
- All prior Network cleanup batches are removed.
- This batch is removed from `network.md`.

## Current Release Blockers

- Network-wide route inventory and evidence shell are not yet complete.
- Network UI/UX evidence, responsive behavior, accessibility, and visual smoke are not yet complete.
- Network security boundary negative-path evidence is not yet complete.
- External identifier governance for MC, DOT, EIN, SCAC, VIN, trailer, device, provider, facility, port/rail, and customer/vendor identifiers is not yet complete.
- Data classification matrix, field-level ownership, and high-risk field owner signoffs are not yet complete.
- API consumer registry and contract deprecation policy are not yet complete.
- Test data, seed, sandbox, anonymized data, and fake/demo record governance are not yet complete.
- Performance/scale targets, pagination limits, export/import caps, bulk caps, report caps, index requirements, and slow-query thresholds are not yet complete.
- Concurrency and conflict resolution for simultaneous edits, imports, provider sync, approvals, legal hold, bulk updates, and repair/replay are not yet complete.
- Offline/provider degraded mode and fail-closed dependency behavior are not yet complete.
- Localization and regional rules for timezones, units, addresses, phones, Canadian/Mexican/cross-border fields, and language-ready labels are not yet complete.
- Network event history, confidence/freshness, retention, legal hold detail, and historical snapshot policy are not yet complete.
- Network command center and universal search are not yet complete.
- Contact ledger, communication history, consent, and portal exposure matrix are not yet complete.
- Address normalization, identity resolution, duplicate governance, and merge/repair policy are not yet complete.
- Customers production-freeze evidence is not yet complete.
- Shippers production-freeze evidence is not yet complete.
- Carriers production-freeze evidence is not yet complete.
- Assets production-freeze evidence is not yet complete.
- Locations production-freeze evidence is not yet complete.
- Cross-module relationships and New Load readiness are not yet proven.
- Unified Network permissions, audit, rate limits, and stable errors need targeted proof.
- Risk/watchlist, approvals, bulk operations, ownership queues, steward coverage, and escalation SLAs are not yet complete.
- Network notification rules, SLA dashboard, role-based views, and queue ownership evidence are not yet complete.
- Network migration/backfill strategy and existing-record readiness baselines are not yet complete.
- Evidence retention policy for screenshots, exports, dry-runs, audit samples, test artifacts, readiness outputs, security evidence, freeze evidence, and signoffs is not yet complete.
- Release kill switches for imports, exports, search, bulk operations, portal exposure, provider sync, notifications, risky writes, reports, diagnostics, webhooks, and repair/replay are not yet complete.
- Production support handoff, owner rota, severity definitions, on-call expectations, rollback authority, known limitations, and first-week monitoring checklist are not yet complete.
- Support runbook UX and safe diagnostic evidence are not yet complete.
- Network consumer contracts for operations, finance, compliance, search, reporting, notifications, and portals are not yet complete.
- Network reporting and analytics readiness is not yet complete.
- Import/export/data quality/master data governance evidence is not yet complete.
- Provider boundaries, API versioning, privacy, diagnostics, and compatibility evidence are not yet complete.
- Data repair, disaster recovery, provider replay, and search-index recovery evidence are not yet complete.
- Network-wide database readiness and backfill evidence are not yet complete.
- Network observability decision is not yet recorded.
- Business, operations, compliance/security, database, and integration owner signoffs are not yet recorded.

## Production Freeze Caveats

- No fake/demo network records.
- No raw SQL, stack traces, provider payloads, credentials, tokens, cookies, database URLs, signed URLs, storage keys, or debug copy.
- No unrestricted contacts, private notes, restricted instructions, bank/remittance/tax fields, insurance documents, compliance documents, precise locations, telematics/provider data, customer-specific rules, carrier-private data, asset cost/accounting data, or support diagnostics leakage.
- No hidden search-match leakage, cross-tenant leakage, unrestricted external identifier exposure, timeline leakage, notification leakage, reporting bypass, or historical snapshot rewrites.
- No unclassified Network fields, ownerless high-risk fields, undocumented consumer contract changes, silent deprecations, production-polluting seed/test data, uncapped exports/imports/bulk actions/reports, hidden provider-degraded writes, or kill-switch bypasses.
- No bulk action, approval, portal exposure, merge, repair, replay, legal hold release, purge, provider sync, or search/index rebuild without explicit route ownership, permission, audit, and owner evidence.
- No broad compile/build/full-suite test unless explicitly requested.
- Real business, operations, compliance/security, database, and integration owner signoff is required before production freeze.
