# Enterprise Production Operations Tasks

1. [ ] Add command-center ownership filters.
   - Filter by responsible role, assignment state, assignment source, and ownership block state.
   - Keep owner text search working with fallback queues.
   - Preserve cursor and sort state when ownership filters change.
   - Add tests for filter normalization and backend route parameters.

2. [ ] Add exception lifecycle policy.
   - Define allowed transitions for open, assigned, escalated, resolved, reopened, suppressed, and closed states.
   - Require reason codes for every state change.
   - Prevent duplicate active exceptions for the same record and reason.
   - Add tests for invalid transitions and duplicate prevention.

3. [ ] Add reason-code governance.
   - Store supported reason codes by module and action.
   - Allow company-specific codes with admin approval.
   - Require mapping to next action, severity, and SLA impact.
   - Add tests for invalid codes and fallback labels.

4. [ ] Add operational handoff workflow.
   - Support shift handoff notes, owner transfer, unresolved blocker summary, and next action queue.
   - Redact restricted notes from unauthorized users.
   - Link handoffs to load, task, tender, tracking, document, and LTL records.
   - Add tests for handoff creation, visibility, and audit.

5. [ ] Add supervisor review queue.
   - Surface risky overrides, stale ownership, missed SLA, bulk changes, and repeated failures.
   - Support approve, reject, request info, and assign actions.
   - Audit every supervisor decision.
   - Add tests for permissions and routing.

6. [ ] Add feature degradation policy.
   - Keep unaffected operations workflows usable when one provider or module fails.
   - Disable only unsafe actions.
   - Show concise degraded-state messages.
   - Add tests for provider outage and partial data responses.

7. [ ] Add operational data quality checks.
   - Detect missing owner, missing customer, missing carrier, missing documents, impossible dates, invalid status, duplicate references, and orphaned records.
   - Route corrections to the correct tab and owner.
   - Track correction status.
   - Add tests for detection, routing, and tenant isolation.

8. [ ] Add operations export controls.
   - Gate exports by permission.
   - Redact restricted fields and include filter metadata.
   - Enforce size and frequency limits.
   - Add tests for redaction, audit, and denied exports.

9. [ ] Add retention and legal hold policy.
   - Define retention for activity, audit, exceptions, handoffs, exports, notifications, and attachments.
   - Preserve legal hold records.
   - Block destructive deletion without explicit permission.
   - Add tests for retention classification and hold behavior.

10. [ ] Add incident response runbook.
   - Document diagnosis, owner escalation, rollback, smoke tests, and customer-safe status language.
   - Cover Code Engine, database, STLoads, EDI, tracking, document, and auth incidents.
   - Link relevant routes and dashboards.
   - Add tests or docs checks for runbook coverage.

11. [ ] Add production smoke tests.
   - Cover login, dashboard, loads, tasks, load boards, tracking, EDI tenders, documents, document templates, customers, carriers, shippers, locations, and assets.
   - Verify no placeholder data for normal accounts.
   - Verify demo pack isolation for `info@xyzxpressltd.com`.
   - Add a repeatable smoke-test script.

12. [ ] Add browser support and accessibility gates.
   - Define supported desktop and mobile browser matrix.
   - Target keyboard access, focus visibility, contrast, reduced motion, and screen-reader labels.
   - Keep dense operations tables usable on narrow screens.
   - Add tests or documented manual checks for each workflow.

13. [ ] Add performance budgets.
   - Set API latency, initial render, refresh, export, search, and bulk-action budgets.
   - Add realistic row-count targets.
   - Track regression thresholds.
   - Add tests or load-test docs for production volumes.

14. [ ] Add disaster recovery validation.
   - Define backup, restore, RTO, RPO, migration rollback, and smoke verification.
   - Validate that audit and exception history restore correctly.
   - Document manual recovery steps.
   - Add tests or docs checks for recovery coverage.
