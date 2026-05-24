# Dashboard Completion Tasks

1. [ ] Add dashboard layout reset.
    - Reset section order, panel state, density, column order, and inspector width.
    - Confirm before resetting.
    - Add tests for reset payload construction.

2. [ ] Add dashboard filter drawer.
    - Provide advanced filters without crowding the header.
    - Include section, status, owner, exception, date, customer, carrier, and load board scope.
    - Keep URL query state authoritative.

3. [ ] Add dashboard date range controls.
    - Support today, tomorrow, this week, custom pickup, and custom delivery windows.
    - Validate invalid ranges client-side.
    - Persist the active range in the URL.

4. [ ] Add dashboard active-filter summary.
    - Show terse filter chips for every active filter.
    - Show clear all only when dashboard filters exist.
    - Preserve unrelated query parameters.

5. [ ] Add dashboard mobile navigation behavior.
    - Keep the left rail usable on narrow screens.
    - Let the inspector open as a full-height sheet.
    - Ensure the dashboard scrolls vertically and horizontally where needed.

6. [ ] Add dashboard empty-state visual consistency.
    - Use the same spacing, border, and tone across all section empty states.
    - Keep labels section-owned and concise.
    - Do not add onboarding or marketing copy.

7. [ ] Add dashboard loading skeleton policy.
    - Reserve table and card dimensions while loading.
    - Use neutral blocks only, not fake records.
    - Add tests that loading state does not render placeholder row data.

8. [ ] Add dashboard error state visual policy.
    - Render section-specific error states.
    - Keep retry controls close to the failed section.
    - Preserve usable data from other sections.

9. [ ] Add dashboard accessibility pass.
    - Verify keyboard navigation across panels, tables, controls, filters, and inspector.
    - Ensure focus states remain visible on the dark theme.
    - Add tests for ARIA labels on interactive controls.

10. [ ] Add dashboard API contract types.
    - Define summary, load, exception, task, health, activity, preference, and bulk response structs.
    - Keep nullable fields explicit.
    - Add deserialize tests for empty, populated, and backwards-compatible responses.

11. [ ] Add dashboard data route.
    - Create `GET /api/dashboard`.
    - Return all visible dashboard sections from PostgreSQL.
    - Require authenticated session middleware and company scoping.

12. [ ] Add dashboard summary route.
    - Create `GET /api/dashboard/summary`.
    - Return active loads, uncovered loads, late pickups, late deliveries, open exceptions, and overdue tasks.
    - Keep zero values real and never seeded by UI defaults.

13. [ ] Add dashboard load console route.
    - Create `GET /api/dashboard/loads`.
    - Support paging, sorting, filters, and selected-row hydration.
    - Return stable record ids for refresh reconciliation.

14. [ ] Add dashboard exceptions route.
    - Create `GET /api/dashboard/exceptions`.
    - Return exception type, severity, source record, owner, status, and route target.
    - Support late pickup, late delivery, missing document, billing hold, and carrier issue filters.

15. [ ] Add dashboard my work route.
    - Create `GET /api/dashboard/tasks`.
    - Return tasks assigned to the signed-in operator by default.
    - Allow admin owner filters when permissioned.

16. [ ] Add dashboard health route.
    - Create `GET /api/dashboard/health`.
    - Return database, loadboard, search, document, auth, and queue provider states.
    - Require admin permission.

17. [ ] Add dashboard activity route.
    - Create `GET /api/dashboard/activity`.
    - Return recent load, task, document, message, accounting, and loadboard activity.
    - Use backend timestamps only.

18. [ ] Add dashboard preference persistence routes.
    - Create `GET /api/dashboard/preferences`.
    - Create `PUT /api/dashboard/preferences`.
    - Persist layout, density, columns, panel state, inspector state, and saved layouts per user.

19. [ ] Replace local-only dashboard preferences.
    - Load saved preferences after session resolution.
    - Fall back to local storage only when the API is unavailable.
    - Debounce preference writes and surface save failures tersely.

20. [ ] Add dashboard saved layout routes.
    - Create `GET /api/dashboard/layouts`.
    - Create `POST /api/dashboard/layouts`.
    - Create `PUT /api/dashboard/layouts/:layout_id`.
    - Create `DELETE /api/dashboard/layouts/:layout_id`.

21. [ ] Add dashboard refresh route.
    - Create `POST /api/dashboard/refresh`.
    - Return fresh section payloads and stale-section metadata.
    - Attach request correlation ids.

22. [ ] Add dashboard selected-record hydration route.
    - Create `GET /api/dashboard/records/:record_kind/:record_id`.
    - Return inspector details for loads, tasks, exceptions, health events, and activity items.
    - Return not-found safely when the record disappears.

23. [ ] Add dashboard action routes.
    - Create `POST /api/dashboard/actions/create-task`.
    - Create `POST /api/dashboard/actions/assign`.
    - Create `POST /api/dashboard/actions/status`.
    - Validate permissions and company scope on every action.

24. [ ] Add dashboard bulk action route.
    - Create `POST /api/dashboard/bulk`.
    - Validate selected record ids server-side.
    - Return success, failure, skipped, and changed counts.

25. [ ] Add dashboard export route.
    - Create `GET /api/dashboard/export`.
    - Support load console and exception exports.
    - Require export permission and audit logging before enabling UI access.

26. [ ] Add dashboard stream route.
    - Create `GET /api/dashboard/stream` or an equivalent polling contract.
    - Push changed counts and stale notifications.
    - Keep polling fallback documented.

27. [ ] Add dashboard route error contract.
    - Standardize error codes, messages, correlation ids, retryability, and section scope.
    - Keep operator-facing messages terse.
    - Add tests for auth, permission, validation, rate limit, stale data, and server errors.

28. [ ] Add dashboard frontend data loader.
    - Fetch dashboard data from the backend route.
    - Split the response into section-specific state.
    - Avoid rendering stale records as newly refreshed.

29. [ ] Add load console rows.
    - Render real load records from dashboard data.
    - Keep the empty row only when no records are returned.
    - Wire row selection to the inspector.

30. [ ] Add dashboard summary metrics.
    - Render real summary metrics from backend data.
    - Hide unavailable metrics.
    - Add tests for empty, zero, and populated summary states.

31. [ ] Add exception queue.
    - Render live exception records grouped or sorted by severity.
    - Link each exception to its source record.
    - Keep severity labels short.

32. [ ] Add my work queue.
    - Render tasks assigned to the signed-in operator.
    - Include due, status, source route, and owner when available.
    - Sort overdue tasks first.

33. [ ] Add operational health feed.
    - Render provider state, last check, latency, and failure reason.
    - Hide the section when permission is missing.
    - Show stale state when health data is older than the allowed window.

34. [ ] Add activity feed.
    - Render recent activity with actor, source, timestamp, and route target.
    - Keep activity grouped by recency.
    - Avoid chatty or duplicated activity rows.

35. [ ] Add dashboard search execution.
    - Submit dashboard search from the header input.
    - Write query state to the URL.
    - Preserve active filters while searching.

36. [ ] Add section filter behavior.
    - Filter dashboard data by selected section.
    - Keep filter chips synchronized with the URL.
    - Clear section filters without clearing unrelated parameters.

37. [ ] Add status filter behavior.
    - Filter load rows by status.
    - Filter exception rows by severity when applicable.
    - Add tests for multi-section status filtering.

38. [ ] Add owner filter behavior.
    - Filter records by owner id or email.
    - Default the my work section to the signed-in operator.
    - Keep admin-wide owner filters explicit.

39. [ ] Add exception filter behavior.
    - Support late pickup, late delivery, missing document, billing hold, and carrier issue filters.
    - Ignore unknown exception values.
    - Add URL round-trip tests.

40. [ ] Add customer and carrier filters.
    - Support customer and carrier ids in dashboard query state.
    - Resolve display labels from backend data.
    - Keep filters company-scoped.

41. [ ] Add pickup and delivery filters.
    - Support pickup and delivery date windows.
    - Validate invalid date ranges.
    - Keep backend and frontend date parsing aligned.

42. [ ] Add load board scope filters.
    - Filter by internal loads, StLoads-originated loads, and pushed-to-loadboard loads.
    - Keep labels aligned with the loadboard integration.
    - Document query parameters in `apiroutes.md`.

43. [ ] Add dashboard pagination.
    - Page load console rows independently from other sections.
    - Preserve selected rows across page changes when possible.
    - Show no pagination controls for empty sections.

44. [ ] Add dashboard sorting.
    - Sort load console columns from table headers.
    - Persist sort state in the URL.
    - Keep backend and frontend sort keys aligned.

45. [ ] Add dashboard column metadata.
    - Define column ids, labels, sort keys, data types, and permission requirements.
    - Prevent hidden required identity columns.
    - Add tests for unknown and duplicate column metadata.

46. [ ] Add dashboard stale-data indicator.
    - Show last successful refresh time.
    - Mark the page stale when refresh fails or exceeds allowed age.
    - Avoid blocking existing records during transient failures.

47. [ ] Add dashboard loading states.
    - Distinguish initial load from refresh.
    - Keep table dimensions stable while loading.
    - Do not show placeholder records.

48. [ ] Add dashboard error recovery.
    - Show section-specific fetch errors.
    - Provide retry controls per failed section.
    - Preserve successful sections when one section fails.

49. [ ] Add dashboard offline behavior.
    - Detect offline browser state.
    - Disable mutation actions while offline.
    - Keep existing read-only records visible.

50. [ ] Add dashboard inspector data binding.
    - Populate inspector fields from selected backend records.
    - Fetch expanded details when needed.
    - Clear selection when backend access is denied or record no longer exists.

51. [ ] Add inspector actions.
    - Open records from the inspector.
    - Create tasks from selected load and exception records.
    - Hide actions the user lacks permission to run.

52. [ ] Add inspector history.
    - Track recently inspected records per user.
    - Allow reopening recent selections.
    - Clear inaccessible records from history.

53. [ ] Add dashboard optimistic update policy.
    - Update UI immediately only for safe state changes.
    - Reconcile optimistic changes with backend responses.
    - Roll back failed changes with a terse error.

54. [ ] Add dashboard concurrency handling.
    - Detect stale updates for bulk and inspector actions.
    - Return changed-record counts.
    - Keep UI state consistent after partial failures.

55. [ ] Add dashboard audit logging.
    - Log preference changes, refreshes that trigger backend sync, bulk actions, exports, and inspector actions.
    - Include actor, company, correlation id, route, and record ids.
    - Do not log secrets or full payload dumps.

56. [ ] Add dashboard auth middleware coverage.
    - Verify every dashboard route requires an authenticated session.
    - Redirect browser requests safely when unauthenticated.
    - Return JSON auth errors for API requests.

57. [ ] Add dashboard permission middleware.
    - Enforce view, admin, export, bulk action, assignment, and status-change permissions.
    - Keep permission names documented.
    - Add tests for denied and allowed roles.

58. [ ] Add dashboard company scoping.
    - Scope every query by company or workspace id.
    - Prevent cross-company record hydration.
    - Add regression tests for cross-company ids.

59. [ ] Add dashboard CSRF protection for mutations.
    - Protect preference writes, action routes, bulk routes, and exports where required.
    - Return safe errors for missing or invalid tokens.
    - Add middleware tests.

60. [ ] Add dashboard rate limiting.
    - Limit refresh, search, bulk, action, stream, and export routes separately.
    - Return operator-safe rate limit errors.
    - Record rate limit events for audit review.

61. [ ] Add dashboard input validation.
    - Validate query params, sort keys, page cursors, ids, and action payloads.
    - Ignore unknown optional filters safely.
    - Reject malformed mutation payloads.

62. [ ] Add dashboard database query layer.
    - Create typed query functions for summary, loads, exceptions, tasks, health, activity, and preferences.
    - Keep SQL company-scoped.
    - Add tests with local PostgreSQL fixtures.

63. [ ] Add dashboard migrations.
    - Add tables for user preferences, saved layouts, audit events, and optional dashboard health snapshots.
    - Include rollback migrations.
    - Document migration order.

64. [ ] Add dashboard database indexes.
    - Index company, status, owner, due timestamp, pickup timestamp, delivery timestamp, updated timestamp, and source ids.
    - Add indexes required for loadboard-linked rows.
    - Document expected query plans.

65. [ ] Add dashboard cache policy.
    - Define cache TTLs for health, summary, and activity sections.
    - Avoid caching permission-filtered data across users.
    - Invalidate cache after mutations.

66. [ ] Add dashboard loadboard integration fields.
    - Surface loadboard source id, push status, last sync, and sync errors.
    - Link pushed loads to the loadboard portal when available.
    - Keep route targets documented in `apiroutes.md`.

67. [ ] Add dashboard push-to-loadboard action.
    - Provide a permissioned action for eligible loads.
    - Call the loadboard integration route.
    - Show success, rejected, and partial failure states.

68. [ ] Add dashboard document readiness indicators.
    - Show missing POD, rate confirmation, BOL, invoice, and tender document states.
    - Link document exceptions to source records.
    - Keep labels concise.

69. [ ] Add dashboard accounting readiness indicators.
    - Show billing hold, invoice ready, invoice sent, payment issue, and margin review states.
    - Link accounting exceptions to source records.
    - Require accounting permission where needed.

70. [ ] Add dashboard tracking indicators.
    - Show tracking stale, location missing, ETA risk, and carrier update needed states.
    - Link to tracking records.
    - Use backend timestamps for freshness.

71. [ ] Add dashboard message indicators.
    - Show unread customer, carrier, and internal message counts.
    - Link to message records.
    - Avoid showing message content without permission.

72. [ ] Add dashboard task creation from records.
    - Pre-fill task context from selected load, exception, activity, or health event.
    - Persist source record links.
    - Add tests for generated task payloads.

73. [ ] Add dashboard assignment workflow.
    - Assign selected tasks, loads, or exceptions to users.
    - Validate assignees belong to the company.
    - Audit assignment changes.

74. [ ] Add dashboard acceptance criteria.
    - Define measurable acceptance criteria for each dashboard section.
    - Include empty, loading, loaded, error, permission-denied, and stale states.
    - Require tests or manual QA evidence before marking a section complete.

75. [ ] Add dashboard ready and done standards.
    - Define what makes a dashboard task ready to start.
    - Define what makes a dashboard task done.
    - Include code, tests, route docs, migration notes, and local verification.

76. [ ] Add dashboard release phasing.
    - Split dashboard delivery into v1 production, v1 hardening, and later enhancements.
    - Keep v1 limited to required operator workflows.
    - Mark any non-v1 item clearly in the task notes.

77. [ ] Add per-phase rollback plan.
    - Document rollback steps for each dashboard release phase.
    - Include frontend-only rollback, API rollback, migration rollback, and Code Engine revision rollback.
    - Require rollback verification before production deploy.

78. [ ] Add dashboard migration risk classification.
    - Classify each migration as low, medium, or high risk.
    - Identify blocking, destructive, and backfill migrations.
    - Require rollback notes for every dashboard migration.

79. [ ] Add dashboard load testing.
    - Define load targets for dashboard initial load, refresh, filters, pagination, and exports.
    - Test realistic company-scoped record volumes.
    - Record results and bottlenecks in production documentation.

80. [ ] Add dashboard browser support matrix.
    - Define supported desktop and mobile browsers.
    - Verify scrolling, tables, inspector, filters, and modals in supported browsers.
    - Document unsupported browser behavior.

81. [ ] Add dashboard WCAG target.
    - Set the dashboard accessibility target.
    - Verify contrast, keyboard access, focus visibility, labels, and reduced motion.
    - Add remediation tasks for any failed checks.

82. [ ] Add dashboard incident response notes.
    - Document how to diagnose dashboard outage, stale data, failed loadboard sync, and database errors.
    - Include log and metric locations.
    - Include escalation contacts or owner roles.

83. [ ] Add dashboard configuration validation.
    - Validate required dashboard environment variables at startup.
    - Validate database, loadboard, auth, and export configuration.
    - Fail safely with clear server logs when config is missing.

84. [ ] Add dashboard data quality checks.
    - Check for orphaned load, task, exception, document, and activity references.
    - Detect invalid statuses and missing company ids.
    - Surface data quality failures in admin health only.

85. [ ] Add dashboard idempotency.
    - Add idempotency keys for mutation, bulk, export, and loadboard push routes where needed.
    - Prevent duplicate actions on retry.
    - Add tests for repeated requests.

86. [ ] Add dashboard pagination consistency.
    - Ensure pagination remains stable while records change.
    - Use cursor or deterministic ordering where needed.
    - Preserve selected records across page refreshes when possible.

87. [ ] Add dashboard contract tests.
    - Test frontend expectations against backend dashboard response contracts.
    - Cover backwards-compatible optional fields.
    - Fail when route docs and typed contracts drift.

88. [ ] Add dashboard runbook.
    - Document local checks, production checks, common failures, and recovery steps.
    - Include Code Engine, database, logs, metrics, and rollback commands.
    - Keep the runbook free of secrets.

89. [ ] Add dashboard post-deploy smoke test.
    - Verify login, dashboard load, refresh, filters, inspector, permissions, and one safe action after deploy.
    - Verify no demo records appear.
    - Record the smoke test result in release notes.

90. [ ] Add dashboard monitoring alerts.
    - Alert on route error rate, latency, stale data, loadboard failures, and database failures.
    - Keep alert thresholds tied to the performance budget.
    - Document alert owners.

91. [ ] Add dashboard export controls.
    - Require export permission for dashboard exports.
    - Audit every export with actor, company, filters, and row count.
    - Add limits for export size and frequency.

92. [ ] Add dashboard retention compliance.
    - Define retention for dashboard audit events, exports, activity rows, and health snapshots.
    - Align retention with company and regulatory requirements.
    - Add cleanup tasks or jobs where required.

93. [ ] Add dashboard disaster recovery validation.
    - Verify dashboard behavior after database restore or Code Engine rollback.
    - Verify preference and audit data recovery.
    - Document recovery gaps before production signoff.

94. [ ] Add dashboard task dependency labels.
    - Mark tasks that must happen before others.
    - Label API prerequisites before UI tasks.
    - Label migration prerequisites before route use.

95. [ ] Add dashboard owner labels.
    - Tag tasks by area: frontend, backend, middleware, database, docs, QA, and DevOps.
    - Assign an owner role for each production task.
    - Keep ownership visible in the task text or release tracker.

96. [ ] Add dashboard risk labels.
    - Tag high-risk tasks for migration, security, performance, production deploy, and external dependency risk.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated as implementation changes.

97. [ ] Add dashboard v1 production scope marker.
    - Mark which tasks are required for v1 production.
    - Mark later hardening and enhancement tasks separately.
    - Prevent non-v1 work from blocking the first production release unless it is a safety issue.

98. [ ] Add dashboard production blockers.
    - Block release on failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leaks, or failed Code Engine smoke tests.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.

99. [ ] Add dashboard manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

100. [ ] Add dashboard production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require business or dispatcher signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.









