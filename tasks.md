# Tasks Completion Tasks

1. [ ] Build the production tasks table shell.
    - Render real backend task data only.
    - Use a dense full-width table with sticky header.
    - Support horizontal scrolling without layout breakage.
    - Preserve dark professional styling consistent with Saber TMS.

2. [ ] Add task table column set.
    - Include task ID, title, status, priority, owner, team or queue, due date, related entity type, related entity, source, created by, last update, and SLA state.
    - Hide permission-restricted columns when the user lacks access.
    - Keep labels terse and operator-facing.
    - Prevent columns from collapsing into unreadable widths.

3. [ ] Add tasks saved views.
    - Provide My Tasks, Unassigned, Overdue, Due Today, Exceptions, Load Follow-ups, Document Follow-ups, Accounting Follow-ups, and STLoads Issues.
    - Support custom user saved views.
    - Persist selected view per user.
    - Keep saved views compact and easy to scan.

4. [ ] Add tasks command bar.
    - Include search, assignee filter, status filter, priority filter, due date filter, type filter, related entity filter, refresh, export, and New Task.
    - Disable actions the user cannot perform.
    - Keep controls compact.
    - Preserve filter state in the URL.

5. [ ] Add task search behavior.
    - Search by task ID, title, related load, related customer, related carrier, related document, related invoice, source, and owner.
    - Debounce search input.
    - Prevent broad empty searches unless filtered.
    - Add tests for search URL behavior.

6. [ ] Add advanced task filters.
    - Filter by status, priority, owner, queue, due date, type, source, related entity type, related entity, SLA state, and escalation state.
    - Show active filter chips.
    - Allow clearing individual filters.
    - Keep filters permission-aware.

7. [ ] Add stable task sorting.
    - Sort by priority, due date, status, owner, queue, related entity, source, last update, and SLA state.
    - Use deterministic tie breakers.
    - Persist sort in URL and user preferences.
    - Reject invalid sort tokens server-side.

8. [ ] Add task pagination or virtualization.
    - Keep large task queues responsive.
    - Preserve selected task during refresh and pagination.
    - Use stable backend cursors.
    - Avoid layout jumps while loading more rows.

9. [ ] Add task selection model.
    - Select one task for inspector details.
    - Preserve selection after refresh when the task still exists.
    - Clear selection safely when the task disappears.
    - Support keyboard movement through task rows.

10. [ ] Add task keyboard navigation.
    - Arrow through task rows.
    - Press Enter to open the inspector.
    - Press Escape to close the inspector.
    - Prevent shortcuts from stealing focus inside inputs.

11. [ ] Add right-side task inspector drawer.
    - Show selected task summary, related entity snapshot, comments, activity timeline, linked documents/messages, assignment history, SLA state, escalation state, and actions.
    - Keep drawer scrollable.
    - Make drawer responsive on tablet and mobile.
    - Show no-selection state without placeholder records.

12. [ ] Add task summary inspector section.
    - Show task title, status, priority, owner, queue, due date, type, source, related entity, created by, and last update.
    - Display missing required data clearly.
    - Keep labels short.
    - Hide restricted fields without permission.

13. [ ] Add related entity snapshot.
    - Show compact details for related load, customer, carrier, document, invoice, or STLoads issue.
    - Link to the related record when permitted.
    - Keep snapshot data read-only unless task action requires mutation.
    - Handle missing related records safely.

14. [ ] Add task comments.
    - Add comments to tasks.
    - Show comment author and timestamp.
    - Redact sensitive values where required.
    - Audit comment creation and deletion when supported.

15. [ ] Add task activity timeline.
    - Show creation, assignment, status, priority, due date, comment, escalation, related entity, and completion events.
    - Sort by backend timestamp.
    - Include actor and source when available.
    - Keep sensitive values out of timeline display.

16. [ ] Add linked documents and messages section.
    - Show documents and messages linked to the task.
    - Permission-gate sensitive documents and message bodies.
    - Allow linking existing documents or messages when permitted.
    - Record link changes in the activity timeline.

17. [ ] Add task assignment history.
    - Show owner changes and queue changes.
    - Include actor, timestamp, and reason when available.
    - Support reassignment action when permitted.
    - Audit every assignment change.

18. [ ] Add task SLA and escalation section.
    - Show due soon, overdue, stale, escalated, and blocked states.
    - Show escalation owner and escalation timestamp.
    - Support escalation action when permitted.
    - Add tests for SLA state mapping.

19. [ ] Add task action buttons.
    - Support create, assign, reassign, update status, change priority, change due date, add comment, link entity, complete, cancel, reopen, escalate, and export when permitted.
    - Disable unsafe actions with clear reason text.
    - Use idempotency keys for retryable writes.
    - Audit every mutation.

20. [ ] Add bulk task operations.
    - Support bulk assign.
    - Support bulk status update.
    - Support bulk priority update.
    - Support bulk export.
    - Show partial success and per-task failure details.

21. [ ] Add task lifecycle state machine.
    - Define valid task statuses and transitions.
    - Reject invalid backend transitions.
    - Show only legal next actions in the UI.
    - Add tests for allowed and rejected transitions.

22. [ ] Add task type taxonomy.
    - Support load follow-up, carrier call, customer update, tracking check, document request, billing review, rate confirmation, STLoads sync issue, exception resolution, claim/OS&D follow-up, and internal admin task.
    - Keep task types stable and documented.
    - Permission-gate task types where needed.
    - Add tests for type normalization.

23. [ ] Add task priority rules.
    - Define supported priority values.
    - Make priority sortable and filterable.
    - Surface high-priority unassigned tasks.
    - Audit priority changes.

24. [ ] Add task due date rules.
    - Validate due dates.
    - Track due soon and overdue states.
    - Preserve timezone correctness.
    - Add tests for date boundary behavior.

25. [ ] Add unassigned queue workflow.
    - Show unassigned tasks prominently.
    - Allow assignment from queue when permitted.
    - Track queue ownership.
    - Alert on unassigned high-priority tasks.

26. [ ] Add stale task detection.
    - Define stale thresholds by task type or priority.
    - Mark stale tasks.
    - Provide refresh or escalation action when useful.
    - Add tests for stale task classification.

27. [ ] Add tasks blocking indicators.
    - Mark tasks blocking load close, billing, documents, tracking, or STLoads sync.
    - Show blocker reason in row and inspector.
    - Link blocker state to related entity readiness.
    - Add tests for blocking categories.

28. [ ] Add task alert states.
    - Alert on overdue tasks, due soon tasks, unassigned high-priority tasks, stale tasks, escalated tasks, and tasks blocking critical workflows.
    - Keep alerts terse.
    - Make alerts actionable.
    - Add tests for alert category mapping.

29. [ ] Add task optimistic update handling.
    - Optimistically reflect safe status, assignment, priority, and due date changes.
    - Reconcile with backend response.
    - Roll back on backend rejection.
    - Show failure without losing table context.

30. [ ] Add task refresh behavior.
    - Refresh table and inspector without clearing current context.
    - Mark stale sections when partial refresh fails.
    - Keep existing tasks visible during refresh.
    - Record refresh route impact in API documentation.

31. [ ] Add task empty and no-results states.
    - Show true empty state only when backend returns no tasks.
    - Show no-results state when filters hide available tasks.
    - Offer clear filters action.
    - Do not render demo or placeholder rows.

32. [ ] Add task loading states.
    - Distinguish initial load, refresh, pagination, inspector hydration, comments loading, and bulk action loading.
    - Keep loading copy short.
    - Prevent loading states from resizing columns.
    - Preserve accessibility labels.

33. [ ] Add task error states.
    - Handle permission denied, offline, stale data, backend unavailable, partial failure, rate limited, and related entity unavailable.
    - Keep error messages operator-safe.
    - Provide scoped retry actions.
    - Avoid full-screen failure when existing data can remain visible.

34. [ ] Add permission-aware task UI.
    - Gate create, assign, update, complete, cancel, reopen, escalate, comment, link entity, admin, and export controls.
    - Hide restricted data.
    - Disable restricted actions with clear reason where useful.
    - Add tests for permission-controlled rendering.

35. [ ] Add task tenant isolation enforcement.
    - Scope every task query and mutation by company.
    - Reject cross-company task access.
    - Prevent null-company bypass.
    - Add backend tests for cross-company read and write attempts.

36. [ ] Add task backend routes.
    - Add task list route.
    - Add task detail route.
    - Add task create route.
    - Add task update route.
    - Add task comments route.
    - Add task activity route.
    - Record all routes in `apiroutes.md`.

37. [ ] Add task route pagination and filters.
    - Support backend paging, sorting, search, status, priority, owner, queue, due date, type, source, related entity, SLA, and escalation filters.
    - Use stable cursors.
    - Validate query parameters.
    - Add route contract tests.

38. [ ] Add task comments backend contract.
    - Support listing comments.
    - Support creating comments.
    - Enforce permissions.
    - Audit comment mutations.
    - Return safe errors.

39. [ ] Add task audit logging.
    - Audit every task mutation.
    - Record actor, company, route, operation, task id, related entity, correlation ID, before state, and after state.
    - Redact sensitive values.
    - Add audit tests.

40. [ ] Add task export controls.
    - Audit every export.
    - Enforce export permission.
    - Enforce row count and rate limits.
    - Prevent restricted fields from leaking into exports.

41. [ ] Add task idempotency.
    - Require idempotency keys for task create, assignment, status update, priority update, due date update, comments, bulk actions, and reopen/cancel/complete actions.
    - Detect duplicate retries.
    - Reject conflicting retries.
    - Add backend tests for retry behavior.

42. [ ] Add task concurrency control.
    - Use version or updated-at guards on mutations.
    - Reject stale writes.
    - Show updated-by-another-user conflict state.
    - Add tests for conflict behavior.

43. [ ] Add task CSRF protection.
    - Require CSRF header for task mutations.
    - Exempt safe reads.
    - Return safe machine-readable errors.
    - Add middleware tests.

44. [ ] Add task rate limits.
    - Rate limit reads, writes, comments, exports, bulk actions, and escalation actions separately.
    - Use user and company buckets.
    - Return retryable rate-limit errors.
    - Audit rate-limit events when useful.

45. [ ] Add task permissions policy.
    - Define permissions for read, create, update, assign, comment, escalate, admin, export, and bulk actions.
    - Enforce permissions in backend routes.
    - Reflect permissions in UI controls.
    - Add tests for every permission.

46. [ ] Add task database indexes.
    - Index company, status, priority, owner, queue, due date, type, related entity, SLA state, escalation state, and updated timestamp.
    - Add partial indexes for open, overdue, unassigned, and escalated tasks.
    - Keep migrations idempotent.
    - Document query plan expectations.

47. [ ] Add task retention policy.
    - Define retention for tasks, comments, activity events, exports, and audit rows.
    - Support legal or regulatory hold where needed.
    - Document cleanup behavior.
    - Add tests or docs covering retention expectations.

48. [ ] Add task sensitive data redaction.
    - Redact credentials, restricted notes, contact data, financial data, and sensitive related entity fields from logs and unauthorized responses.
    - Redact sensitive values in audit filters.
    - Add tests for redaction.
    - Document redaction policy.

49. [ ] Add responsive tasks layout.
    - Keep desktop task table dense.
    - Use horizontal scroll for wide table content.
    - Convert inspector to a full-height sheet on narrow screens.
    - Keep command bar usable on tablet and mobile.

50. [ ] Add task accessibility coverage.
    - Provide keyboard focus states.
    - Use accessible table semantics.
    - Provide labels for icon-only actions.
    - Meet contrast requirements in dark mode.

51. [ ] Add task user preference persistence.
    - Persist column visibility, density, saved view, sort, filters, and inspector width per user.
    - Restore preferences from backend when available.
    - Fall back to local storage only when needed.
    - Provide reset to production defaults.

52. [ ] Add task observability.
    - Add structured logs for route, operation, company, actor, task id, correlation ID, result, and duration.
    - Track query latency, mutation failures, overdue count, unassigned count, escalation count, and bulk action failures.
    - Define alert thresholds.
    - Link metrics to operations runbook.

53. [ ] Add task monitoring alerts.
    - Alert on high error rate, slow task queries, escalation spikes, overdue task spikes, failed exports, and auth failures.
    - Assign owners.
    - Define severity.
    - Document response steps.

54. [ ] Add task runbook.
    - Document common incidents and recovery actions.
    - Include auth failure, queue backlog, task mutation failure, export failure, and database issue.
    - Include rollback steps.
    - Include smoke test commands.

55. [ ] Add task API contract versioning.
    - Version task list, detail, comment, activity, and export response contracts.
    - Preserve backward-compatible fields.
    - Document breaking-change rules.
    - Add contract tests for older supported responses.

56. [ ] Add task command and event separation.
    - Treat task actions as commands.
    - Treat activity timeline rows as recorded facts.
    - Prevent UI-only state from becoming source of truth.
    - Document command and event boundaries.

57. [ ] Add task multi-tab and multi-user behavior.
    - Handle the same user editing a task in two tabs.
    - Handle two users editing the same task.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

58. [ ] Add task feature degradation policy.
    - Define behavior when related load data is unavailable.
    - Define behavior when comments are unavailable.
    - Define behavior when exports are unavailable.
    - Keep unaffected task workflows usable.

59. [ ] Add task import support if bulk intake is required.
    - Validate task title, type, owner, queue, due date, priority, and related entity.
    - Reject invalid rows with row-level errors.
    - Avoid creating partial unsafe tasks.
    - Audit import attempts.

60. [ ] Add task release phasing.
    - Mark v1 required tasks.
    - Mark v1 blockers.
    - Mark later hardening tasks.
    - Define explicit cut scope for the first production release.

61. [ ] Add task ownership labels.
    - Label tasks by frontend, backend, database, middleware, QA, DevOps, docs, and business ownership.
    - Assign one accountable owner role per task.
    - Keep ownership visible in the task text or release tracker.
    - Use owner labels during production signoff.

62. [ ] Add task risk labels.
    - Label tasks with security, migration, performance, external dependency, production deploy, compliance, and data quality risk where applicable.
    - Require extra verification for high-risk tasks.
    - Keep risk labels updated when implementation scope changes.
    - Use risk labels to determine release blockers.

63. [ ] Add task dependency labels.
    - Mark backend and API prerequisites before UI tasks.
    - Mark migration prerequisites before route use.
    - Mark related entity route prerequisites before inspector workflows.
    - Mark route documentation prerequisites before production signoff.

64. [ ] Add task definition of done.
    - Require tests for changed behavior.
    - Require `apiroutes.md` updates for route changes.
    - Require no placeholder or demo data.
    - Require auth, permission, tenant isolation, and smoke-check evidence.
    - Require accepted UX behavior on desktop and tablet.

65. [ ] Add task production blockers.
    - Block release on failed tests, missing routes, broken auth, cross-company leak, unverified migrations, missing rollback path, failed queue workflows, or failed Code Engine smoke checks.
    - Keep blockers visible in release documentation.
    - Require explicit resolution before deploy.
    - Record blocker owner and risk label.

66. [ ] Add task manual QA credential policy.
    - Document that credentials are never stored in the repo.
    - Prevent credentials from appearing in screenshots, logs, fixtures, or release notes.
    - Use environment variables or secret manager for smoke tests.
    - Rotate any credential accidentally exposed during QA.

67. [ ] Add task production signoff checklist.
    - Require engineering signoff for tests, migrations, route contracts, tenant isolation, and rollback.
    - Require ops signoff for Code Engine, secrets, monitoring, and smoke tests.
    - Require dispatcher or business signoff for workflow correctness.
    - Record signoff status in release documentation before deployment.

68. [ ] Add task queue management.
    - Support operational queues for dispatch, tracking, documents, billing, compliance, customer service, and STLoads exceptions.
    - Allow authorized users to move tasks between queues.
    - Track queue changes in the audit log.
    - Filter and report by queue.

69. [ ] Add task team workload view.
    - Show task counts by owner, queue, priority, overdue state, and due-today state.
    - Exclude users and queues outside the current company.
    - Link workload rows back to filtered task views.
    - Keep the view based on live backend counts.

70. [ ] Add task assignment rules.
    - Route new tasks to a default queue or owner by task type, source, customer, lane, or related entity.
    - Allow rule changes only for authorized users.
    - Audit rule creation, update, and deletion.
    - Fall back to an unassigned queue when no rule matches.

71. [ ] Add task templates.
    - Create reusable templates for common operational tasks.
    - Include title pattern, task type, default priority, default queue, due offset, and required related entity rules.
    - Prevent templates from creating invalid tasks.
    - Audit template usage.

72. [ ] Add recurring task support.
    - Support daily, weekly, monthly, and custom recurring task schedules.
    - Generate due tasks idempotently.
    - Allow pausing and ending recurrence.
    - Audit generated recurring task instances.

73. [ ] Add task dependency and blocking logic.
    - Allow a task to block another task or load workflow step.
    - Show blocked and blocking relationships in the inspector.
    - Prevent completion rules from being bypassed when a hard dependency is open.
    - Add tests for dependency cycles and invalid references.

74. [ ] Add task escalation policies.
    - Define escalation rules by priority, queue, type, due date, and SLA state.
    - Escalate to configured users or queues.
    - Record escalation history.
    - Prevent repeated duplicate escalations for the same condition.

75. [ ] Add task notification preferences.
    - Let users configure notifications for assignments, mentions, due-soon tasks, overdue tasks, comments, escalations, and queue changes.
    - Respect company-level notification controls.
    - Store preferences per user.
    - Keep notification settings permission-aware.

76. [ ] Add in-app task notifications.
    - Notify assigned users when tasks are created, reassigned, commented on, escalated, completed, reopened, or due soon.
    - Mark notifications read and unread.
    - Link notifications directly to the task inspector.
    - Avoid duplicate notification spam.

77. [ ] Add task mention support.
    - Support mentioning users in task comments.
    - Restrict mentions to users visible within the company boundary.
    - Notify mentioned users.
    - Audit mention creation.

78. [ ] Add task attachments.
    - Attach permitted documents, images, and files to a task.
    - Enforce file type, file size, virus scanning, and tenant isolation rules.
    - Show attachment metadata in the inspector.
    - Audit upload, download, and removal.

79. [ ] Add task-to-document workflow integration.
    - Create tasks from missing, rejected, expired, or unreadable documents.
    - Link document tasks back to the document record.
    - Close or update document tasks when document status changes.
    - Prevent cross-company document links.

80. [ ] Add task-to-load workflow integration.
    - Create tasks from load exceptions, appointment misses, tracking gaps, tender issues, carrier issues, and closeout blockers.
    - Link tasks to the load timeline.
    - Surface open blocking tasks on the related load.
    - Prevent load closeout when required blocking tasks remain open.

81. [ ] Add task-to-accounting workflow integration.
    - Create tasks for billing holds, missing rate confirmations, invoice disputes, customer approval delays, and carrier pay review.
    - Link accounting tasks to invoice or settlement records.
    - Restrict accounting task fields by permission.
    - Audit accounting task completion.

82. [ ] Add task-to-tracking workflow integration.
    - Create tasks for stale check calls, missing GPS events, late pickup risk, late delivery risk, and unresolved tracking exceptions.
    - Link tasks to tracking events.
    - Update tracking task status when the related exception clears.
    - Avoid duplicate tracking tasks for the same active exception.

83. [ ] Add task-to-loadboard workflow integration.
    - Create tasks for failed STLoads publish, sync mismatch, posting rejection, stale posting, and loadboard response follow-up.
    - Link tasks to the loadboard posting or STLoads sync record.
    - Retry eligible loadboard actions from authorized task actions.
    - Audit all loadboard task actions.

84. [ ] Add task service-level dashboard widgets.
    - Show overdue tasks, due-today tasks, unassigned high-priority tasks, escalated tasks, blocked tasks, and queue backlog.
    - Drive widgets from backend aggregates.
    - Link each widget to a filtered task view.
    - Hide widgets the user cannot access.

85. [ ] Add task bulk action review step.
    - Show affected task count before bulk assign, status, priority, queue, due date, or escalation changes.
    - Warn when selected tasks cross queues or related entity types.
    - Require confirmation for high-risk bulk changes.
    - Return per-task success and failure results.

86. [ ] Add task undo-safe mutation feedback.
    - Show clear success and failure states after task actions.
    - Roll back optimistic UI updates when the backend rejects the change.
    - Preserve user input on validation failure.
    - Avoid silent failures.

87. [ ] Add task stale data protection.
    - Use version checks or updated-at checks for task updates.
    - Reject stale writes with a conflict response.
    - Let the user refresh and reapply changes.
    - Test concurrent update conflicts.

88. [ ] Add task validation rules.
    - Require valid title, status, priority, type, owner or queue, due date rules, and related entity rules.
    - Reject invalid status transitions.
    - Reject references outside the current company.
    - Return field-level validation errors.

89. [ ] Add task lifecycle state machine tests.
    - Test create, assign, start, pause, complete, cancel, reopen, escalate, and close transitions.
    - Test invalid transitions.
    - Test permission-restricted transitions.
    - Test audit creation for every lifecycle transition.

90. [ ] Add task database indexes.
    - Index company ID, status, priority, owner, queue, due date, type, source, related entity, SLA state, and updated timestamp.
    - Add composite indexes for common saved views.
    - Verify query plans for large task volumes.
    - Document index intent.

91. [ ] Add task archival policy.
    - Define when completed and canceled tasks become archived.
    - Keep archived tasks searchable for authorized users.
    - Exclude archived tasks from active operational views by default.
    - Preserve audit history after archival.

92. [ ] Add task retention policy.
    - Define retention windows for tasks, comments, attachments, audit records, exports, and notifications.
    - Align retention with company and compliance requirements.
    - Prevent unauthorized hard deletion.
    - Document retention behavior.

93. [ ] Add task export audit controls.
    - Record who exported task data, when, with which filters, and how many rows.
    - Enforce export permissions.
    - Redact restricted fields.
    - Rate-limit large exports.

94. [ ] Add task CSV export.
    - Export the current filtered and sorted task result set.
    - Include only permitted columns.
    - Use stable column names.
    - Stream large exports without blocking the UI.

95. [ ] Add task API route documentation.
    - Document list, detail, create, update, assign, bulk action, comments, activity, attachments, exports, queues, templates, recurrence, and notification routes in `apiroutes.md`.
    - Include request methods, auth requirements, permissions, query parameters, and response shapes.
    - Mark routes that still need implementation.
    - Keep route names consistent with existing Saber TMS API style.

96. [ ] Add task API integration tests.
    - Test authenticated and unauthenticated access.
    - Test tenant isolation on every route.
    - Test permissions for read, create, update, assign, export, template, and admin actions.
    - Test invalid inputs and conflict responses.

97. [ ] Add task frontend interaction tests.
    - Test saved views, filters, sorting, selection, inspector, create task, assign task, complete task, comments, and bulk actions.
    - Test empty, loading, error, partial failure, and permission-restricted states.
    - Test keyboard navigation.
    - Test responsive layout.

98. [ ] Add task smoke tests.
    - Verify the Tasks tab loads for an authenticated user.
    - Verify the list route returns data scoped to the company.
    - Verify create, assign, comment, complete, and reopen actions.
    - Verify unauthenticated task routes are rejected.

99. [ ] Add task migration rollback plan.
    - Document rollback for task tables, indexes, templates, recurrence, comments, attachments, and notifications.
    - Keep rollback compatible with production data safety.
    - Identify irreversible migration steps.
    - Require migration verification before deployment.

100. [ ] Add task production readiness review.
    - Verify no demo data or placeholder records appear.
    - Verify all routes are documented.
    - Verify tests, smoke checks, tenant isolation, permissions, observability, and rollback are complete.
    - Require signoff before the Tasks tab is considered production ready.

101. [ ] Add business-hours SLA calendars.
    - Calculate due soon and overdue states using company operating hours.
    - Support weekends, holidays, timezone rules, and customer-specific SLA calendars where required.
    - Recalculate SLA state when calendar settings change.
    - Add tests for weekend, holiday, timezone, and after-hours boundaries.

102. [ ] Add shift handoff workflow.
    - Allow unresolved tasks to be handed off between users, teams, or queues.
    - Require handoff notes for high-priority, overdue, escalated, or blocking tasks.
    - Track sender, receiver, timestamp, and handoff reason.
    - Show handoff history in the task inspector and audit log.

103. [ ] Add duplicate task detection.
    - Detect duplicate active tasks by company, task type, source, related entity, blocker category, and normalized title.
    - Warn users before creating likely duplicates.
    - Prevent integrations from creating duplicate active tasks for the same unresolved condition.
    - Add tests for duplicate detection and allowed non-duplicate cases.

104. [ ] Add task merge and link workflow.
    - Allow authorized users to link related tasks.
    - Allow safe merge of duplicate tasks into a single retained task.
    - Preserve comments, activity history, attachments, related entities, and audit records during merge.
    - Record merge and link actions in the audit log.

105. [ ] Add external task notification channels.
    - Support email, SMS, and webhook notification channels where enabled.
    - Respect user preferences, company controls, and quiet hours.
    - Redact restricted task fields from outbound notifications.
    - Audit notification delivery attempts and failures.

106. [ ] Add task calendar view.
    - Show task due dates, follow-ups, recurring tasks, escalations, and handoffs on a calendar layout.
    - Filter calendar entries by owner, queue, status, priority, type, and related entity.
    - Link calendar entries to the task inspector.
    - Keep calendar data scoped by company and permissions.

107. [ ] Add task role matrix documentation.
    - Document which roles can read, create, assign, reassign, update, complete, cancel, reopen, escalate, comment, export, archive, manage templates, manage rules, and manage queues.
    - Align UI controls with backend permission enforcement.
    - Add permission test coverage for every role/action pair.
    - Record the matrix in production documentation.

108. [ ] Add task performance targets.
    - Define maximum acceptable list load time, filter response time, sort response time, mutation latency, inspector hydration time, and export generation time.
    - Define tested maximum queue size and task volume.
    - Add load tests for common task views and high-volume queues.
    - Block production readiness when performance targets are not met.

109. [ ] Add task webhook and event publishing.
    - Publish events for task created, assigned, updated, commented, escalated, completed, canceled, reopened, archived, merged, and deleted where supported.
    - Include tenant-safe event payloads with stable event IDs.
    - Support retry, dead-letter handling, and idempotent consumers.
    - Document event contracts in `apiroutes.md` or integration documentation.

110. [ ] Add legacy task migration and import path.
    - Define accepted source formats for open work items from legacy systems.
    - Map legacy status, priority, owner, due date, comments, and related entity fields into Saber TMS task records.
    - Validate imported rows with row-level errors and no unsafe partial imports.
    - Audit migration runs and provide rollback or correction procedures.

111. [ ] Add task deletion policy.
    - Define whether tasks can ever be hard-deleted.
    - Prefer cancel or archive workflows for normal operational removal.
    - Restrict hard deletion to authorized administrative or compliance workflows if supported.
    - Audit every delete, cancel, and archive action.

112. [ ] Add supervisor review queue.
    - Surface tasks requiring manager review, escalation approval, merge approval, blocked critical workflow review, or failed automation review.
    - Restrict supervisor actions by role.
    - Track review outcome, reviewer, timestamp, and reason.
    - Link review results back to task activity history.

113. [ ] Add task data quality checks.
    - Detect missing owner or queue, impossible due dates, orphaned related entities, invalid source records, invalid status values, and stale unresolved blockers.
    - Report data quality issues by company and queue.
    - Provide correction workflows for authorized users.
    - Add scheduled checks and tests for each quality rule.

114. [ ] Add task automation guardrails.
    - Require source links, confidence indicators, and audit records for automated task creation, updates, summaries, or recommendations.
    - Allow human override of automation results.
    - Prevent automation from completing, deleting, exporting, or escalating tasks without explicit policy.
    - Log automation failures and rejected recommendations.

115. [ ] Add task disaster recovery validation.
    - Verify tasks, comments, attachments, notifications, audit logs, templates, recurrence schedules, and queue settings restore correctly from backups.
    - Define recovery time and recovery point targets.
    - Run restore validation before production readiness signoff.
    - Document disaster recovery procedure and evidence.

116. [ ] Add task dependency map.
    - Mark dependencies on Loads, Documents, Tracking, Accounting, Loadboards, auth, notifications, database migrations, and external integrations.
    - Identify which dependencies block v1 release.
    - Keep dependency labels visible in the implementation tracker.
    - Update dependencies when route contracts or workflow ownership changes.

117. [ ] Add task v1 cut line.
    - Separate required production scope from later enterprise hardening.
    - Mark every Tasks tab item as v1, v1 blocker, hardening, or later.
    - Require explicit approval before moving a blocker out of v1.
    - Keep the cut line visible during implementation and release planning.

118. [ ] Add task operator acceptance script.
    - Walk through create task, assign, comment, escalate, complete, reopen, bulk update, export, and audit verification.
    - Include dispatcher and supervisor workflows.
    - Record expected results for each step.
    - Require business acceptance before production release.

119. [ ] Add task negative test script.
    - Verify cross-company access fails.
    - Verify unauthorized actions fail.
    - Verify stale writes fail.
    - Verify duplicate active task creation is blocked.
    - Verify exports redact restricted fields.

120. [ ] Add task post-deploy monitoring checklist.
    - Monitor task route error rates, query latency, mutation failures, queue backlog, overdue spikes, notification failures, and export failures after release.
    - Define first-hour and first-day review windows.
    - Assign owners for monitoring response.
    - Record post-deploy findings in release documentation.
