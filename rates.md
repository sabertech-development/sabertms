# Rates UI/UX Production Polish

## Purpose

Bring the Rates workspace from route-backed scaffold to production-ready enterprise operator workbench while preserving the current Saber TMS dark enterprise UI language, tenant boundaries, permissions, redaction, audit expectations, and route-backed data only.

Do not add fake/demo business rows. Do not expose raw API copy, SQL, stack traces, tokens, credentials, route internals, provider payloads, unauthorized customer/carrier data, cost, margin, or carrier-pay values.

## Priority Polish Pass

### 1. Status Strip Cleanup

- Reduce the visual weight of system chips such as `Saber TMS`, `Route-backed workspace`, `Last refreshed by current workspace data`, `Viewport checked`, `Keyboard ready`, `No raw copy`, and `Route safe`.
- Consolidate them into one compact status strip.
- Keep status copy short and operational.
- Avoid making status chips compete with the actual Rates work area.

Acceptance:
- Status strip fits on desktop without wrapping awkwardly.
- Status strip remains readable on narrow widths.
- No raw route/debug copy is visible.

### 2. Tabs And Saved Views

- Keep workflow tabs as:
  - `Active`
  - `Pending Approval`
  - `Expired`
  - `Drafts`
  - `Import Review`
- Move `Saved Views` out of the workflow tab row and into a saved-view control near filters.
- Prevent `Saved Views` from wrapping underneath the tab row like a broken tab.
- Use horizontal scroll or responsive compression if tabs overflow.

Acceptance:
- Tabs stay in one coherent row or controlled scroll region.
- Saved views behave like saved filters/views, not workflow status tabs.
- Selected tab state is clear and keyboard accessible.

### 3. Dense Filter Bar

- Replace the tall one-column filter stack with a compact enterprise filter bar or grid.
- Include:
  - Search rates
  - Customer
  - Carrier
  - Lane
  - Mode
  - Equipment
  - Effective status
  - Approval state
  - More filters
- Add clear filter actions:
  - `Apply`
  - `Clear`
  - `Save View`
  - `Reset View`
- Show active filter chips or a concise active-filter count.

Acceptance:
- Table appears higher in the first viewport.
- Filters do not look like oversized buttons.
- Operators can clear filters without guessing.
- Saved view actions are permission-aware and route-backed.

### 4. Table Work Surface

- Bring the Rates table higher on the page.
- Keep horizontal scroll inside the table region only.
- Add or verify:
  - Sticky table header
  - Sort indicators
  - Column picker
  - Export control
  - Compact/comfortable density
  - Selected row state
  - Keyboard row navigation
- Avoid page-wide horizontal scroll.

Acceptance:
- Main rows are visible as early as possible.
- Table has stable dimensions and no layout jump.
- Cost and margin columns are hidden or redacted unless permission allows.

### 5. Empty And No-Result States

- Replace generic `No records yet` with tab-aware copy:
  - `No active rates`
  - `No pending approval rates`
  - `No expired rates`
  - `No draft rates`
  - `No import rows`
  - `No saved view results`
- Show safe next actions only when permission allows:
  - `New Rate`
  - `Clear filters`
  - `Import rates`
- Never invent business rows.

Acceptance:
- Empty state reflects selected tab and active filters.
- Permission-denied actions are omitted or disabled with safe reason.
- Empty state does not expose internal route names or raw errors.

### 6. Right Inspector Polish

- Keep empty inspector concise:
  - `No rate selected`
  - `Select a rate to review details.`
- Avoid long paragraphs and large blank value tables when no rate is selected.
- When a rate is selected, group details clearly:
  - Summary
  - Parties
  - Lane and equipment
  - Pricing
  - Accessorials and fuel
  - Effective window
  - Approval
  - Version history
  - Documents/evidence
  - Activity/audit
  - Support details
- Support details should remain collapsed by default.

Acceptance:
- Empty inspector is useful without feeling verbose.
- Selected inspector shows real route-backed data only.
- Restricted financial fields are redacted server-side first and reflected in UI.

### 7. Inspector Actions

- Separate read-only detail sections from action groups.
- Group actions as:
  - Primary: `Edit`, `Clone`, `Submit`
  - Approval: `Approve`, `Reject`, `Request Changes`
  - Lifecycle: `Expire`, `Renew`, `Archive`, `Restore`
  - Support: `Activity`, `Documents`, `Audit`
- Disabled actions must show an operator-safe reason.
- Actions must be route-backed or omitted.

Acceptance:
- No action is a dead button.
- Approval actions respect self-approval, permissions, stale version, and evidence blockers.
- Lifecycle actions preserve audit and version history.

### 8. New Rate Workflow

- `New Rate` should open a real drawer, modal, or dedicated workflow.
- Required sections:
  - Parties
  - Lane
  - Equipment
  - Pricing
  - Accessorials/Fuel
  - Effective Window
  - Approval/Evidence
  - Review & Save
- Support multiple rate entry:
  - Add another rate
  - Save all drafts
  - Submit all for approval
  - Partial-success review
- Support draft persistence through route-backed APIs only.

Acceptance:
- Operators can add and save multiple rates.
- Drafts are durable and tenant-scoped.
- Invalid rows stay visible and never apply silently.

### 9. Rate Selection In New Load

- Add a route-backed rate selector to the New Load flow.
- Selector should show eligible active approved rates by:
  - Customer
  - Lane
  - Mode
  - Equipment
  - Effective date
  - Service level
- Cost/margin values must be redacted unless permission allows.
- Show safe no-match, multi-match, expired-match, stale-version, and permission-redacted outcomes.

Acceptance:
- Load builders can select an eligible rate from a dropdown/search.
- Selecting a rate does not create fake usage.
- Chosen rate is auditable and preserves rate version.

### 10. Import Review Workflow

- Import Review needs row-level operational states:
  - Accepted
  - Rejected
  - Warning
  - Duplicate
  - Overlap conflict
  - Missing required fields
  - Permission-restricted values
- Include safe actions:
  - Validate
  - Apply
  - Download rejected rows only if a real route exists
  - Review duplicate
  - Review conflict
- Bad rows never apply silently.

Acceptance:
- Import validation and apply are route-backed.
- Import batch history is visible and tenant-scoped.
- Restricted financial fields stay redacted.

## Missing Production Capabilities

### Saved Views

- Create saved view.
- Rename saved view.
- Delete saved view.
- Set default saved view.
- Persist visible columns, filters, sort, density, and selected tab where supported.
- Keep saved-view metadata free of cost and margin values.

### Approval Queue

- Pending approval queue.
- Approval SLA.
- Required approver role.
- Evidence status.
- Approve, reject, and request changes.
- Self-approval block.
- Stale-version block.
- Audit evidence for every decision.

### Conflict And Duplicate Handling

- Detect duplicate and overlapping rates before:
  - Create
  - Update
  - Approve
  - Import apply
- Compare:
  - Customer
  - Carrier
  - Origin
  - Destination
  - Lane direction
  - Mode
  - Equipment
  - Effective dates
  - Rate basis
  - Source
- Show operator-safe conflict warnings.

### Test Rate / Preview

- Route-backed preview only.
- Inputs:
  - Customer
  - Carrier
  - Origin
  - Destination
  - Mode
  - Equipment
  - Service level
  - Effective date
  - Miles/units
  - Accessorials
- Outputs:
  - Matched rate preview
  - Explanation preview
  - No-match reason
  - Multi-match reason
  - Permission redaction
- Must not create loads, invoices, carrier payments, settlements, or fake usage.

### Quote-To-Rate Promotion

- Source quote context.
- Promotion state.
- Approval state.
- Usage limits.
- Original quote preserved.
- No silent contract conversion.

### Version History And Activity

- Active version.
- Previous version.
- Changed fields.
- Actor.
- Timestamp.
- Approval evidence.
- Import evidence.
- Export evidence.
- Rollback/supersede evidence.
- Permissioned correlation details only.

### Documents And Evidence

- Contract documents.
- Rate sheets.
- Email approvals.
- Customer agreements.
- Carrier agreements.
- Import source files.
- Approval notes.
- Retention state.
- Redaction state.
- Evidence-required approval blockers.

### Recovery And Retention

- Approved, used, imported, closed-period, disputed, or evidence-linked rates cannot be hard-deleted.
- Use:
  - Archive
  - Expire
  - Supersede
  - Restore
  - Legal hold
  - Rollback
- Preserve tenant scope, approval rules, closed-period protection, version history, and audit evidence.

### Observability

- Route health.
- Import failures.
- Approval bottlenecks.
- Export failures.
- Slow queries.
- Permission denials.
- Conflict counts.
- Rating no-match events.
- Stale edit conflicts.
- Rollback events.
- Redaction decisions.
- Operator-safe support summaries only.

## Final Accessibility And Responsive Pass

Verify:
- Desktop, laptop, narrow, and mobile-adjacent layouts.
- No overlapping text.
- No raw concatenated labels.
- No page-wide horizontal scroll outside the table.
- Stable focus order.
- Accessible names.
- Visible focus states.
- Keyboard operation.
- Responsive inspector drawer/sheet for narrow widths.
- Empty, loading, no-results, denied, degraded, failed, stale-version, conflict, approval-blocked, import-failed, export-empty, and support-denied states preserve context.

## Additional Missing Production Areas

### Rate Books

- Customer rate books.
- Carrier rate books.
- Contract rate books.
- Tariff rate books.
- Spot/quote-derived rate books.
- Rate book effective window.
- Rate book owner.
- Rate book approval state.
- Rate book version history.
- Rate book import/export.
- Rate book customer visibility.
- Rate book carrier visibility.
- Rate book default rules.
- Rate book lane groups.
- Rate book equipment groups.
- Rate book accessorial/fuel schedules.
- Rate book renewal workflow.

Acceptance:
- Enterprise customers can manage groups of related rates as a governed rate book, not only individual rows.
- Rate books preserve tenant scope, version history, permissions, redaction, evidence, and audit.
- Individual rate rows can still be inspected and acted on inside the rate book.

### Data Model Depth

- Rate groups and packages for customers with multiple lanes.
- Rate source-of-truth hierarchy:
  - Contract
  - Tariff
  - Quote
  - Manual
  - Import
  - API
- Parent/child relationships for replacements.
- Parent/child relationships for renewals.
- Parent/child relationships for supersedes.
- Rate ownership metadata:
  - Owner
  - Team
  - Watcher
  - Approver
  - Steward
- Explicit lifecycle states beyond active, pending, expired, and draft:
  - Archived
  - Superseded
  - Replaced
  - Renewal due
  - Renewal in progress
  - Legal hold
  - Disputed
  - Closed-period locked
  - Suspended

Acceptance:
- Operators can understand a rate's lineage, owner, source, and lifecycle without support digging.
- Lifecycle states determine allowed actions and safe disabled reasons.

### Pricing Detail Depth

- Accessorial pricing tables with effective dates.
- Fuel surcharge tables with index, source, and date.
- Minimum charge interaction with tiers.
- Maximum charge interaction with tiers.
- Stop-off pricing.
- Multi-stop pricing.
- Detention rules.
- Layover rules.
- Free-time rules.
- Weekend modifiers.
- Holiday modifiers.
- After-hours modifiers.
- Hazmat surcharges.
- Temperature-control surcharges.
- Commodity surcharges.
- Customer bill and carrier pay side-by-side governance.

Acceptance:
- Rates can support real transportation pricing complexity without hiding business logic in notes.
- Buy-side and margin-sensitive values remain permission-gated.

### Rate Matching Depth

- Origin/destination hierarchy:
  - Facility
  - City
  - Metro
  - Postal
  - State
  - Region
  - Country
- One-way rules.
- Round-trip rules.
- Directional rules.
- Mileage source.
- Mileage tolerance.
- Lane aliases.
- Facility aliases.
- Precedence conflict resolution.
- Match confidence score.
- Explanation for skipped rates.

Acceptance:
- Operators can see why a rate matched, why another rate was skipped, and how confident the match is.
- Match confidence does not expose restricted financial details.

### Financial Controls

- Margin floor by customer.
- Margin floor by lane.
- Margin floor by mode.
- Margin floor by equipment.
- Negative margin block.
- Manual override approval.
- Cost-only/buy-rate handling.
- Sell-only/customer-rate handling.
- Currency future policy.
- Tax future policy.
- Fee future policy.
- Finance closeout lock.

Acceptance:
- Financial risk is blocked or routed for approval before rates are used.
- Cost-only and sell-only records are explicit, permissioned, and auditable.

### User Workflow Depth

- Rate request workflow from operations.
- Pricing review task creation.
- Renewal workflow.
- Contract renewal workflow.
- Customer-specific rate book view.
- Carrier-specific rate book view.
- Create rate from load.
- Create rate from quote.
- Create rate from tender.
- Duplicate as draft workflow.
- Rate owner assignment.
- Rate reassignment.
- Watcher/subscriber workflow.

Acceptance:
- Operators can request, review, create, duplicate, renew, and assign rates from real operational workflows.
- Every workflow remains route-backed and auditable.

### Admin And Governance Depth

- Approval delegation.
- Segregation of duties.
- Audit export.
- Legal hold.
- Retention policy.
- Data-quality queue.
- Migration/backfill evidence.
- Support-only diagnostics.
- Governance steward assignment.
- Finance owner signoff.
- Operations owner signoff.
- Security owner signoff.
- QA owner signoff.

Acceptance:
- Governance is explicit and inspectable.
- Support diagnostics never expose raw internals to normal operators.

### Integration Point Depth

- New Load rate selector.
- Quote rate selector.
- EDI tender pricing review.
- Load board posting price source.
- Accounting invoice rating.
- Carrier pay rating.
- Customer portal visibility.
- Carrier portal visibility.
- Reporting and analytics.
- API consumer versioning.
- Unsupported external mutation path documentation.

Acceptance:
- Rates become the source of pricing truth across load creation, quoting, EDI, accounting, carrier pay, portals, and reporting.
- External consumers receive stable and permission-redacted contracts.

### Production Hardening Depth

- Pagination and cursor behavior.
- Large rate-book performance.
- Export limits.
- Import size limits.
- Permission denial states.
- Safe degraded states.
- Browser viewport testing.
- Keyboard navigation.
- Redaction tests.
- Route-doc drift checks.
- Slow-query protection.
- Operator-safe degraded copy.
- Empty export behavior.
- Header-only export behavior.

Acceptance:
- Large customers can operate Rates without performance collapse.
- Every failure mode preserves context and avoids raw technical leakage.

### Commercial Controls

- Contract vs spot vs tariff vs quote-promoted rate classification.
- Customer contract hierarchy.
- Carrier agreement hierarchy.
- Customer-specific margin-floor policy.
- Lane-specific margin-floor policy.
- Team or owner margin-floor policy.
- Mode and equipment margin-floor policy.
- Approval thresholds for low margin.
- Approval thresholds for high carrier cost.
- Approval thresholds for expired-rate use.
- Approval thresholds for manual override.
- Effective-date governance for backdated rates.
- Effective-date governance for future-dated rates.
- Override reason, approver, replacement relationship, and audit evidence for commercial exceptions.

Acceptance:
- Operators can see why a rate is governed by contract, spot, tariff, quote, or fallback rules.
- Low-margin and high-cost rates cannot bypass approval policy.
- Backdated and future-dated rates show safe validation or approval requirements.

### Rating Engine Depth

- Multi-currency future-proofing, even while v1 remains USD-only.
- Mileage provider source and fallback rules.
- Zone and region matching rules.
- Facility alias normalization.
- Postal-code normalization.
- City/state/country normalization.
- Hazmat modifiers.
- Temperature-control modifiers.
- Commodity modifiers.
- Service-level modifiers.
- Mode and equipment compatibility checks.
- Tie-breaker ranking with explainability.
- No-match, multi-match, expired-match, and permission-redacted match outcomes.

Acceptance:
- Rate matching is explainable and deterministic.
- Operators can understand why a rate won, lost, or was skipped.
- Restricted financial values stay redacted in match explanations.

### Operational Workflows

- Rate owner workload queue.
- Team queue assignment.
- Reassignment workflow.
- Watcher/subscriber workflow.
- Rate renewal calendar.
- Expiring-soon alerts.
- Renewal due alerts.
- Bulk renew workflow.
- Bulk expire workflow.
- Bulk replace workflow.
- Bulk owner assignment workflow.
- Dispute workflow for `wrong rate used`.
- Closed-period adjustment workflow.
- Safe rollback path for incorrect approvals, incorrect manual edits, and bad imports.

Acceptance:
- Rates can be worked as an operations queue, not only a static table.
- Every operational workflow preserves tenant scope, audit evidence, and permissions.
- Closed, disputed, paid, exported, or legal-hold records cannot be mutated unsafely.

### Integrations

- New Load rate selector.
- Quote builder rate selector.
- Customer portal visibility rules.
- Carrier portal buy-rate visibility rules.
- EDI tender pricing review integration.
- Accounting and invoice rating handoff.
- Carrier payment rating handoff.
- Reporting-safe rate analytics.
- Export-safe analytics views.
- Rating engine API boundary.
- External mutation paths explicitly unsupported unless intentionally added.

Acceptance:
- Rates can be selected or referenced by loads, quotes, billing, carrier pay, EDI, and reporting without duplicating pricing logic.
- External/internal consumers receive stable, versioned, permission-redacted contracts.
- No consumer can mutate rates through an undocumented route.

### Governance And Retention

- Legal hold on rates.
- Legal hold on evidence.
- Retention policy by rate record.
- Retention policy by rate version.
- Retention policy by import batch.
- Retention policy by export record.
- Retention policy by audit event.
- No hard delete for used, approved, imported, disputed, evidence-linked, or closed-period rates.
- Full audit trail for view.
- Full audit trail for create.
- Full audit trail for edit.
- Full audit trail for approve/reject/request changes.
- Full audit trail for import validate/apply.
- Full audit trail for export.
- Full audit trail for rollback/restore/supersede.
- Support diagnostics permission gate.
- Support diagnostics collapsed by default.

Acceptance:
- Rate history remains defensible for disputes, accounting, and audits.
- Hard delete is blocked for governed records.
- Support users can diagnose safely without exposing raw internals.

### Testing And Freeze Evidence

- Desktop viewport screenshot evidence.
- Laptop viewport screenshot evidence.
- Narrow viewport screenshot evidence.
- Mobile-adjacent viewport screenshot evidence.
- Keyboard-only navigation proof.
- Focus-order proof.
- Accessible-name proof.
- Redaction tests for table, inspector, export, saved views, import review, version history, support details, and activity.
- Permission denial tests.
- Import validation failure tests.
- Import apply partial-success tests.
- Export redaction tests.
- Rate matching tests.
- No-match tests.
- Multi-match tests.
- Expired-match tests.
- Stale-version tests.
- New Load rate-selection tests.
- Quote rate-selection tests.
- Approval queue tests.
- Recovery and rollback tests.
- Route documentation drift checks.

Acceptance:
- Rates cannot be marked production-frozen until targeted evidence exists for UI, backend contracts, middleware, redaction, permissions, route docs, and accessibility.

## Fully Completable Implementation Batches

Each batch must be completed end-to-end across frontend, backend, middleware/permissions, audit/redaction, route documentation, and targeted checks. Do not remove a batch from this file or `enterpriseproduction.md` until its targeted checks pass. Do not add fake/demo business rows.
