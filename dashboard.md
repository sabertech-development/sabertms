# Dashboard Completion Tasks

1. [ ] Add dashboard WCAG target.
    - Set the dashboard accessibility target.
    - Verify contrast, keyboard access, focus visibility, labels, and reduced motion.
    - Add remediation tasks for any failed checks.

2. [ ] Add dashboard incident response notes.
    - Document how to diagnose dashboard outage, stale data, failed loadboard sync, and database errors.
    - Include log and metric locations.
    - Include escalation contacts or owner roles.

3. [ ] Add dashboard configuration validation.
    - Validate required dashboard environment variables at startup.
    - Validate database, loadboard, auth, and export configuration.
    - Fail safely with clear server logs when config is missing.

4. [ ] Add dashboard data quality checks.
    - Check for orphaned load, task, exception, document, and activity references.
    - Detect invalid statuses and missing company ids.
    - Surface data quality failures in admin health only.

5. [ ] Add dashboard idempotency.
    - Add idempotency keys for mutation, bulk, export, and loadboard push routes where needed.
    - Prevent duplicate actions on retry.
    - Add tests for repeated requests.

6. [ ] Add dashboard pagination consistency.
    - Ensure pagination remains stable while records change.
    - Use cursor or deterministic ordering where needed.
    - Preserve selected records across page refreshes when possible.

7. [ ] Add dashboard contract tests.
    - Test frontend expectations against backend dashboard response contracts.
    - Cover backwards-compatible optional fields.
    - Fail when route docs and typed contracts drift.

8. [ ] Add dashboard runbook.
    - Document local checks, production checks, common failures, and recovery steps.
    - Include Code Engine, database, logs, metrics, and rollback commands.
    - Keep the runbook free of secrets.

9. [ ] Add dashboard post-deploy smoke test.
    - Verify login, dashboard load, refresh, filters, inspector, permissions, and one safe action after deploy.
    - Verify no demo records appear.
    - Record the smoke test result in release notes.

10. [ ] Add dashboard monitoring alerts.
    - Alert on route error rate, latency, stale data, loadboard failures, and database failures.
    - Keep alert thresholds tied to the performance budget.
    - Document alert owners.

11. [ ] Add dashboard export controls.
    - Require export permission for dashboard exports.
    - Audit every export with actor, company, filters, and row count.
    - Add limits for export size and frequency.

12. [ ] Add dashboard retention compliance.
    - Define retention for dashboard audit events, exports, activity rows, and health snapshots.
    - Align retention with company and regulatory requirements.
    - Add cleanup tasks or jobs where required.

13. [ ] Add dashboard disaster recovery validation.
    - Verify dashboard behavior after database restore or Code Engine rollback.
    - Verify preference and audit data recovery.
    - Document recovery gaps before production signoff.

14. [ ] Add dashboard task dependency labels.
    - Mark tasks that must happen before others.
    - Label API prerequisites before UI tasks.
    - Label migration prerequisites before route use.

15. [ ] Add dashboard owner labels.
    - Tag tasks by area: frontend, backend, middleware, database, docs, QA, and DevOps.
    - Assign an owner role for each production task.
    - Keep ownership visible in the task text or release tracker.

16. [ ] Add dashboard risk labels.
    - Tag high-risk tasks for migration, security, performance, production deploy, and external dependency risk.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated as implementation changes.

17. [ ] Add dashboard v1 production scope marker.
    - Mark which tasks are required for v1 production.
    - Mark later hardening and enhancement tasks separately.
    - Prevent non-v1 work from blocking the first production release unless it is a safety issue.

18. [ ] Add dashboard production blockers.
    - Block release on failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leaks, or failed Code Engine smoke tests.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.

19. [ ] Add dashboard manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

20. [ ] Add dashboard production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require business or dispatcher signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
