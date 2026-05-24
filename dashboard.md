# Dashboard Completion Tasks

1. [ ] Add inspector actions.
    - Open records from the inspector.
    - Create tasks from selected load and exception records.
    - Hide actions the user lacks permission to run.

2. [ ] Add inspector history.
    - Track recently inspected records per user.
    - Allow reopening recent selections.
    - Clear inaccessible records from history.

3. [ ] Add dashboard optimistic update policy.
    - Update UI immediately only for safe state changes.
    - Reconcile optimistic changes with backend responses.
    - Roll back failed changes with a terse error.

4. [ ] Add dashboard concurrency handling.
    - Detect stale updates for bulk and inspector actions.
    - Return changed-record counts.
    - Keep UI state consistent after partial failures.

5. [ ] Add dashboard audit logging.
    - Log preference changes, refreshes that trigger backend sync, bulk actions, exports, and inspector actions.
    - Include actor, company, correlation id, route, and record ids.
    - Do not log secrets or full payload dumps.

6. [ ] Add dashboard auth middleware coverage.
    - Verify every dashboard route requires an authenticated session.
    - Redirect browser requests safely when unauthenticated.
    - Return JSON auth errors for API requests.

7. [ ] Add dashboard permission middleware.
    - Enforce view, admin, export, bulk action, assignment, and status-change permissions.
    - Keep permission names documented.
    - Add tests for denied and allowed roles.

8. [ ] Add dashboard company scoping.
    - Scope every query by company or workspace id.
    - Prevent cross-company record hydration.
    - Add regression tests for cross-company ids.

9. [ ] Add dashboard CSRF protection for mutations.
    - Protect preference writes, action routes, bulk routes, and exports where required.
    - Return safe errors for missing or invalid tokens.
    - Add middleware tests.

10. [ ] Add dashboard rate limiting.
    - Limit refresh, search, bulk, action, stream, and export routes separately.
    - Return operator-safe rate limit errors.
    - Record rate limit events for audit review.

11. [ ] Add dashboard input validation.
    - Validate query params, sort keys, page cursors, ids, and action payloads.
    - Ignore unknown optional filters safely.
    - Reject malformed mutation payloads.

12. [ ] Add dashboard database query layer.
    - Create typed query functions for summary, loads, exceptions, tasks, health, activity, and preferences.
    - Keep SQL company-scoped.
    - Add tests with local PostgreSQL fixtures.

13. [ ] Add dashboard migrations.
    - Add tables for user preferences, saved layouts, audit events, and optional dashboard health snapshots.
    - Include rollback migrations.
    - Document migration order.

14. [ ] Add dashboard database indexes.
    - Index company, status, owner, due timestamp, pickup timestamp, delivery timestamp, updated timestamp, and source ids.
    - Add indexes required for loadboard-linked rows.
    - Document expected query plans.

15. [ ] Add dashboard cache policy.
    - Define cache TTLs for health, summary, and activity sections.
    - Avoid caching permission-filtered data across users.
    - Invalidate cache after mutations.

16. [ ] Add dashboard loadboard integration fields.
    - Surface loadboard source id, push status, last sync, and sync errors.
    - Link pushed loads to the loadboard portal when available.
    - Keep route targets documented in `apiroutes.md`.

17. [ ] Add dashboard push-to-loadboard action.
    - Provide a permissioned action for eligible loads.
    - Call the loadboard integration route.
    - Show success, rejected, and partial failure states.

18. [ ] Add dashboard document readiness indicators.
    - Show missing POD, rate confirmation, BOL, invoice, and tender document states.
    - Link document exceptions to source records.
    - Keep labels concise.

19. [ ] Add dashboard accounting readiness indicators.
    - Show billing hold, invoice ready, invoice sent, payment issue, and margin review states.
    - Link accounting exceptions to source records.
    - Require accounting permission where needed.

20. [ ] Add dashboard tracking indicators.
    - Show tracking stale, location missing, ETA risk, and carrier update needed states.
    - Link to tracking records.
    - Use backend timestamps for freshness.

21. [ ] Add dashboard message indicators.
    - Show unread customer, carrier, and internal message counts.
    - Link to message records.
    - Avoid showing message content without permission.

22. [ ] Add dashboard task creation from records.
    - Pre-fill task context from selected load, exception, activity, or health event.
    - Persist source record links.
    - Add tests for generated task payloads.

23. [ ] Add dashboard assignment workflow.
    - Assign selected tasks, loads, or exceptions to users.
    - Validate assignees belong to the company.
    - Audit assignment changes.

24. [ ] Add dashboard acceptance criteria.
    - Define measurable acceptance criteria for each dashboard section.
    - Include empty, loading, loaded, error, permission-denied, and stale states.
    - Require tests or manual QA evidence before marking a section complete.

25. [ ] Add dashboard ready and done standards.
    - Define what makes a dashboard task ready to start.
    - Define what makes a dashboard task done.
    - Include code, tests, route docs, migration notes, and local verification.

26. [ ] Add dashboard release phasing.
    - Split dashboard delivery into v1 production, v1 hardening, and later enhancements.
    - Keep v1 limited to required operator workflows.
    - Mark any non-v1 item clearly in the task notes.

27. [ ] Add per-phase rollback plan.
    - Document rollback steps for each dashboard release phase.
    - Include frontend-only rollback, API rollback, migration rollback, and Code Engine revision rollback.
    - Require rollback verification before production deploy.

28. [ ] Add dashboard migration risk classification.
    - Classify each migration as low, medium, or high risk.
    - Identify blocking, destructive, and backfill migrations.
    - Require rollback notes for every dashboard migration.

29. [ ] Add dashboard load testing.
    - Define load targets for dashboard initial load, refresh, filters, pagination, and exports.
    - Test realistic company-scoped record volumes.
    - Record results and bottlenecks in production documentation.

30. [ ] Add dashboard browser support matrix.
    - Define supported desktop and mobile browsers.
    - Verify scrolling, tables, inspector, filters, and modals in supported browsers.
    - Document unsupported browser behavior.

31. [ ] Add dashboard WCAG target.
    - Set the dashboard accessibility target.
    - Verify contrast, keyboard access, focus visibility, labels, and reduced motion.
    - Add remediation tasks for any failed checks.

32. [ ] Add dashboard incident response notes.
    - Document how to diagnose dashboard outage, stale data, failed loadboard sync, and database errors.
    - Include log and metric locations.
    - Include escalation contacts or owner roles.

33. [ ] Add dashboard configuration validation.
    - Validate required dashboard environment variables at startup.
    - Validate database, loadboard, auth, and export configuration.
    - Fail safely with clear server logs when config is missing.

34. [ ] Add dashboard data quality checks.
    - Check for orphaned load, task, exception, document, and activity references.
    - Detect invalid statuses and missing company ids.
    - Surface data quality failures in admin health only.

35. [ ] Add dashboard idempotency.
    - Add idempotency keys for mutation, bulk, export, and loadboard push routes where needed.
    - Prevent duplicate actions on retry.
    - Add tests for repeated requests.

36. [ ] Add dashboard pagination consistency.
    - Ensure pagination remains stable while records change.
    - Use cursor or deterministic ordering where needed.
    - Preserve selected records across page refreshes when possible.

37. [ ] Add dashboard contract tests.
    - Test frontend expectations against backend dashboard response contracts.
    - Cover backwards-compatible optional fields.
    - Fail when route docs and typed contracts drift.

38. [ ] Add dashboard runbook.
    - Document local checks, production checks, common failures, and recovery steps.
    - Include Code Engine, database, logs, metrics, and rollback commands.
    - Keep the runbook free of secrets.

39. [ ] Add dashboard post-deploy smoke test.
    - Verify login, dashboard load, refresh, filters, inspector, permissions, and one safe action after deploy.
    - Verify no demo records appear.
    - Record the smoke test result in release notes.

40. [ ] Add dashboard monitoring alerts.
    - Alert on route error rate, latency, stale data, loadboard failures, and database failures.
    - Keep alert thresholds tied to the performance budget.
    - Document alert owners.

41. [ ] Add dashboard export controls.
    - Require export permission for dashboard exports.
    - Audit every export with actor, company, filters, and row count.
    - Add limits for export size and frequency.

42. [ ] Add dashboard retention compliance.
    - Define retention for dashboard audit events, exports, activity rows, and health snapshots.
    - Align retention with company and regulatory requirements.
    - Add cleanup tasks or jobs where required.

43. [ ] Add dashboard disaster recovery validation.
    - Verify dashboard behavior after database restore or Code Engine rollback.
    - Verify preference and audit data recovery.
    - Document recovery gaps before production signoff.

44. [ ] Add dashboard task dependency labels.
    - Mark tasks that must happen before others.
    - Label API prerequisites before UI tasks.
    - Label migration prerequisites before route use.

45. [ ] Add dashboard owner labels.
    - Tag tasks by area: frontend, backend, middleware, database, docs, QA, and DevOps.
    - Assign an owner role for each production task.
    - Keep ownership visible in the task text or release tracker.

46. [ ] Add dashboard risk labels.
    - Tag high-risk tasks for migration, security, performance, production deploy, and external dependency risk.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated as implementation changes.

47. [ ] Add dashboard v1 production scope marker.
    - Mark which tasks are required for v1 production.
    - Mark later hardening and enhancement tasks separately.
    - Prevent non-v1 work from blocking the first production release unless it is a safety issue.

48. [ ] Add dashboard production blockers.
    - Block release on failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leaks, or failed Code Engine smoke tests.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.

49. [ ] Add dashboard manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

50. [ ] Add dashboard production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require business or dispatcher signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.
