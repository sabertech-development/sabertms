# Enterprise Production Operations Tasks

1. [ ] Add cross-module activity feed.
   - Record tender, load, carrier, tracking, document, invoice, exception, and task events in one activity contract.
   - Link every event to route, actor, company, record type, record ID, and correlation ID.
   - Redact restricted fields by permission.
   - Add tests for ordering, redaction, and tenant isolation.

2. [ ] Add permission and visibility contract.
   - Define internal-only, customer-visible, carrier-visible, accounting-only, and admin-only fields.
   - Block margin, private notes, contact data, audit fields, and override details from unauthorized responses.
   - Apply the same contract to tables, inspectors, exports, notifications, and portals.
   - Add tests for allowlists, denylists, and cross-company isolation.

3. [ ] Add bulk action review.
   - Show exact records affected, skipped, blocked, and why before any bulk mutation.
   - Require confirmation for risky changes.
   - Write one audit envelope plus per-record results.
   - Add tests for mixed success, permission denials, and idempotent retries.

4. [ ] Add operational audit log standard.
   - Record actor, company, route, record IDs, old values, new values, reason, correlation ID, and timestamp for every mutation.
   - Redact sensitive values while preserving useful evidence.
   - Make audit records queryable by record and route.
   - Add tests for audit completeness and redaction.

5. [ ] Add idempotency across Operations writes.
   - Require idempotency keys for create load, accept tender, publish board, retry webhook, generate document, and status mutations.
   - Reject conflicting payloads under the same key.
   - Return replayed successful responses safely.
   - Add tests for duplicate prevention and in-progress conflict handling.

6. [ ] Add production error UX contract.
   - Return plain English operator messages with stable machine codes.
   - Hide raw database, provider, and stack details.
   - Give the next safe action where possible.
   - Add tests for failed auth, validation, conflict, provider outage, and retryable errors.

7. [ ] Add saved views by role.
   - Provide dispatcher, tracking, billing, document, manager, and admin default views.
   - Support user-scoped custom views and company-scoped shared views.
   - Preserve filters, sort, columns, density, and inspector state.
   - Add tests for permissions, reset behavior, and tenant isolation.

8. [ ] Add operational search everywhere.
   - Search load number, customer, carrier, driver, PRO, BOL, PO, reference, tender ID, document ID, and location.
   - Keep behavior consistent across operations tabs.
   - Block broad expensive searches without filters.
   - Add tests for normalization, permissions, and route consistency.

9. [ ] Add data freshness indicators.
   - Show fresh, stale, degraded, failed, and partially refreshed states.
   - Track source freshness for tracking, load boards, EDI, documents, and dashboard widgets.
   - Preserve usable stale data while clearly marking it.
   - Add tests for stale thresholds, recovered state, and source-specific failures.

10. [ ] Add observability for Operations.
   - Emit route latency, failed actions, queue depth, stale records, retries, webhook failures, auth failures, and provider outage metrics.
   - Add structured logs with correlation IDs.
   - Define alerts with owners and severity.
   - Add tests or docs proving metrics, logs, and alerts cover every critical route.

11. [ ] Add release readiness controls.
   - Require smoke tests per operations tab.
   - Validate migrations before deployment.
   - Require route documentation in `apiroutes.md`.
   - Block release for placeholders, unreachable buttons, broken auth, or cross-company leaks.

12. [ ] Add visual contract guardrails.
   - Preserve the current dark, dense, professional operations visual language.
   - Keep tables scrollable, controls compact, and inspectors stable.
   - Prevent cartoon-like tabs, oversized cards, placeholder rows, and verbose instructional copy.
   - Add frontend tests for layout stability and visual-state classes.

13. [ ] Add command-center ownership filters.
   - Filter by responsible role, assignment state, assignment source, and ownership block state.
   - Keep owner text search working with fallback queues.
   - Preserve cursor and sort state when ownership filters change.
   - Add tests for filter normalization and backend route parameters.

14. [ ] Add exception lifecycle policy.
   - Define allowed transitions for open, assigned, escalated, resolved, reopened, suppressed, and closed states.
   - Require reason codes for every state change.
   - Prevent duplicate active exceptions for the same record and reason.
   - Add tests for invalid transitions and duplicate prevention.

15. [ ] Add reason-code governance.
   - Store supported reason codes by module and action.
   - Allow company-specific codes with admin approval.
   - Require mapping to next action, severity, and SLA impact.
   - Add tests for invalid codes and fallback labels.

16. [ ] Add operational handoff workflow.
   - Support shift handoff notes, owner transfer, unresolved blocker summary, and next action queue.
   - Redact restricted notes from unauthorized users.
   - Link handoffs to load, task, tender, tracking, document, and LTL records.
   - Add tests for handoff creation, visibility, and audit.

17. [ ] Add supervisor review queue.
   - Surface risky overrides, stale ownership, missed SLA, bulk changes, and repeated failures.
   - Support approve, reject, request info, and assign actions.
   - Audit every supervisor decision.
   - Add tests for permissions and routing.

18. [ ] Add feature degradation policy.
   - Keep unaffected operations workflows usable when one provider or module fails.
   - Disable only unsafe actions.
   - Show concise degraded-state messages.
   - Add tests for provider outage and partial data responses.

19. [ ] Add operational data quality checks.
   - Detect missing owner, missing customer, missing carrier, missing documents, impossible dates, invalid status, duplicate references, and orphaned records.
   - Route corrections to the correct tab and owner.
   - Track correction status.
   - Add tests for detection, routing, and tenant isolation.

20. [ ] Add operations export controls.
   - Gate exports by permission.
   - Redact restricted fields and include filter metadata.
   - Enforce size and frequency limits.
   - Add tests for redaction, audit, and denied exports.

21. [ ] Add retention and legal hold policy.
   - Define retention for activity, audit, exceptions, handoffs, exports, notifications, and attachments.
   - Preserve legal hold records.
   - Block destructive deletion without explicit permission.
   - Add tests for retention classification and hold behavior.

22. [ ] Add incident response runbook.
   - Document diagnosis, owner escalation, rollback, smoke tests, and customer-safe status language.
   - Cover Code Engine, database, STLoads, EDI, tracking, document, and auth incidents.
   - Link relevant routes and dashboards.
   - Add tests or docs checks for runbook coverage.

23. [ ] Add production smoke tests.
   - Cover login, dashboard, loads, tasks, load boards, tracking, EDI tenders, documents, document templates, customers, carriers, shippers, locations, and assets.
   - Verify no placeholder data for normal accounts.
   - Verify demo pack isolation for `info@xyzxpressltd.com`.
   - Add a repeatable smoke-test script.

24. [ ] Add browser support and accessibility gates.
   - Define supported desktop and mobile browser matrix.
   - Target keyboard access, focus visibility, contrast, reduced motion, and screen-reader labels.
   - Keep dense operations tables usable on narrow screens.
   - Add tests or documented manual checks for each workflow.

25. [ ] Add performance budgets.
   - Set API latency, initial render, refresh, export, search, and bulk-action budgets.
   - Add realistic row-count targets.
   - Track regression thresholds.
   - Add tests or load-test docs for production volumes.

26. [ ] Add disaster recovery validation.
   - Define backup, restore, RTO, RPO, migration rollback, and smoke verification.
   - Validate that audit and exception history restore correctly.
   - Document manual recovery steps.
   - Add tests or docs checks for recovery coverage.
