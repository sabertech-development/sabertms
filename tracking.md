# Tracking Completion Tasks

1. [ ] Build the production tracking table shell.
    - Render real backend tracking data only.
    - Use a dense full-width table with sticky header.
    - Support horizontal scrolling without layout breakage.
    - Preserve dark professional styling consistent with Saber TMS.

2. [ ] Add tracking table column set.
    - Include load number, status, customer, carrier, driver/contact, origin, destination, pickup appointment, delivery appointment, current location, last tracking update, ETA, ETA confidence, next check call due, GPS status, exception state, temperature status, owner, and last updated by.
    - Hide permission-restricted columns when the user lacks access.
    - Keep labels terse and operator-facing.
    - Prevent columns from collapsing into unreadable widths.

3. [ ] Add tracking saved views.
    - Provide Active Tracking, Needs Update, Late Pickup Risk, Late Delivery Risk, No GPS, Check Call Due, In Transit, Delivered Today, Customer Escalations, and STLoads Visibility Issues.
    - Support custom user saved views.
    - Persist selected view per user.
    - Keep saved views compact and easy to scan.

4. [ ] Add tracking command bar.
    - Include search, status filter, date range, customer filter, carrier filter, driver filter, mode filter, exception filter, refresh, export, and Create Task.
    - Disable actions the user cannot perform.
    - Keep controls compact.
    - Preserve filter state in the URL.

5. [ ] Add tracking search behavior.
    - Search by load number, customer, carrier, driver, origin, destination, reference number, current location, and exception state.
    - Debounce search input.
    - Prevent broad empty searches unless filtered.
    - Add tests for search URL behavior.

6. [ ] Add advanced tracking filters.
    - Filter by status, customer, carrier, driver, owner, mode, pickup window, delivery window, last update age, ETA risk, GPS status, exception state, temperature state, and STLoads visibility state.
    - Show active filter chips.
    - Allow clearing individual filters.
    - Keep filters permission-aware.

7. [ ] Add stable tracking sorting.
    - Sort by load number, status, pickup appointment, delivery appointment, last update, ETA, ETA confidence, next check call due, GPS status, exception state, customer, carrier, and owner.
    - Use deterministic tie breakers.
    - Persist sort in URL and user preferences.
    - Reject invalid sort tokens server-side.

8. [ ] Add tracking pagination or virtualization.
    - Keep large active tracking boards responsive.
    - Preserve selected load during refresh and pagination.
    - Use stable backend cursors.
    - Avoid layout jumps while loading more rows.

9. [ ] Add tracking row severity styling.
    - Mark late pickup risk, late delivery risk, stale tracking, no GPS, check call due, customer escalation, route deviation, detention risk, temperature exception, and STLoads sync failure.
    - Use restrained color and strong contrast.
    - Keep row text readable in dark mode.
    - Add tests for severity class mapping.

10. [ ] Add tracking selection model.
    - Select one movement for inspector details.
    - Preserve selection after refresh when the movement still exists.
    - Clear selection safely when the movement disappears.
    - Support keyboard movement through tracking rows.

11. [ ] Add tracking keyboard navigation.
    - Arrow through tracking rows.
    - Press Enter to open the inspector.
    - Press Escape to close the inspector.
    - Prevent shortcuts from stealing focus inside inputs.

12. [ ] Add right-side tracking inspector.
    - Show load summary, route timeline, appointments, current location, ETA history, GPS ping history, check-call history, carrier/driver contact, exceptions, customer update history, related documents, related tasks, audit trail, and actions.
    - Keep the inspector scrollable.
    - Make the inspector responsive on tablet and mobile.
    - Show no-selection state without placeholder records.

13. [ ] Add load summary inspector section.
    - Show load number, status, customer, carrier, driver/contact, owner, origin, destination, mode, equipment, pickup appointment, delivery appointment, and last update.
    - Display missing required data clearly.
    - Keep labels short.
    - Hide restricted fields without permission.

14. [ ] Add route timeline.
    - Show pickup, departure, in-transit milestones, delivery arrival, delivery departure, and closeout events.
    - Sort events by backend timestamp.
    - Show actor and event source.
    - Handle multi-stop routes without visual confusion.

15. [ ] Add appointment detail section.
    - Show pickup and delivery appointment windows with timezone-safe display.
    - Indicate appointment status, arrival status, departure status, and appointment risk.
    - Show missed appointment reason when available.
    - Add tests for timezone boundary behavior.

16. [ ] Add current location section.
    - Show latest known city, state, coordinates when permitted, source, timestamp, and freshness.
    - Flag stale, missing, or low-confidence location data.
    - Avoid displaying fake or placeholder locations.
    - Handle unavailable location services safely.

17. [ ] Add ETA history section.
    - Show ETA changes over time.
    - Include actor, source, confidence, and reason when available.
    - Highlight large ETA shifts.
    - Keep sensitive customer-facing notes permission-gated.

18. [ ] Add GPS ping history.
    - Show recent GPS pings, source, timestamp, coordinates when permitted, and freshness.
    - Flag GPS offline, stale, invalid, or impossible movement.
    - Rate-limit manual GPS refresh.
    - Audit GPS refresh attempts.

19. [ ] Add check-call history.
    - Show manual and automated check calls.
    - Include caller, contact method, contact result, location, ETA, notes, and timestamp.
    - Redact restricted phone, email, and note content.
    - Audit check-call creation and edits.

20. [ ] Add customer update history.
    - Show customer-facing tracking updates sent from Saber TMS.
    - Include recipient, channel, message summary, timestamp, actor, and delivery state.
    - Redact restricted message content.
    - Link updates to the related tracking event where possible.

21. [ ] Add carrier and driver contact section.
    - Show carrier dispatch contact and driver contact when permitted.
    - Hide restricted phone, email, and personal data by permission.
    - Provide contact actions only when allowed.
    - Audit contact-related actions.

22. [ ] Add related documents section.
    - Show PODs, BOLs, lumper receipts, photos, temperature logs, and tracking-related documents.
    - Permission-gate sensitive documents.
    - Link documents to the tracking timeline when relevant.
    - Handle missing documents without placeholder rows.

23. [ ] Add related tasks section.
    - Show open tasks tied to tracking, check calls, ETA, documents, exceptions, and customer updates.
    - Link to the Tasks tab or task inspector.
    - Allow creating a tracking task when permitted.
    - Prevent duplicate active tracking tasks for the same unresolved condition.

24. [ ] Add tracking audit trail.
    - Show tracking mutations, source updates, GPS refreshes, ETA updates, check calls, exception changes, customer updates, and integration retries.
    - Include actor, route, operation, timestamp, correlation ID, and source.
    - Redact sensitive values.
    - Add audit tests.

25. [ ] Add manual check-call action.
    - Allow authorized users to add check-call results.
    - Validate contact result, location, ETA, notes, and timestamp.
    - Use idempotency keys for retryable writes.
    - Update tracking freshness and task state when appropriate.

26. [ ] Add ETA update action.
    - Allow authorized users to update ETA.
    - Require source, confidence, and reason when manually overriding ETA.
    - Validate timezone and appointment window logic.
    - Audit every ETA change.

27. [ ] Add location update action.
    - Allow authorized users to add manual location updates.
    - Validate location format and timestamp.
    - Mark manual source clearly.
    - Prevent impossible or cross-company related updates.

28. [ ] Add pickup arrived and departed actions.
    - Support marking pickup arrival and pickup departure.
    - Validate event order.
    - Update route timeline and exception state.
    - Audit every pickup milestone action.

29. [ ] Add delivery arrived and departed actions.
    - Support marking delivery arrival and delivery departure.
    - Validate event order.
    - Update route timeline and closeout readiness.
    - Audit every delivery milestone action.

30. [ ] Add carrier update request action.
    - Request an update from carrier dispatch or driver when permitted.
    - Track request channel, recipient, timestamp, actor, and response state.
    - Rate-limit repeated requests.
    - Link responses back to tracking history.

31. [ ] Add customer update action.
    - Send customer tracking updates when permitted.
    - Use approved message templates or controlled free text.
    - Record delivery status and recipient.
    - Redact restricted fields from customer-facing content.

32. [ ] Add tracking task creation action.
    - Create tasks from stale tracking, no GPS, late risk, missed appointment, customer escalation, route deviation, detention risk, and integration failure.
    - Link created tasks to the tracking record.
    - Prevent duplicate active tasks for the same unresolved condition.
    - Audit task creation source.

33. [ ] Add tracking exception escalation action.
    - Escalate unresolved tracking exceptions to authorized users or queues.
    - Require reason for escalation.
    - Record escalation owner and timestamp.
    - Avoid repeated duplicate escalations.

34. [ ] Add tracking exception resolution action.
    - Resolve exceptions with reason, actor, and timestamp.
    - Validate that blocking conditions are cleared when required.
    - Update row severity and related tasks.
    - Audit resolution details.

35. [ ] Add link documents and photos action.
    - Attach permitted documents, images, and photos to tracking events.
    - Enforce file type, file size, scanning, and tenant isolation.
    - Show attachment metadata.
    - Audit upload, download, and removal.

36. [ ] Add GPS refresh and retry action.
    - Retry eligible visibility provider syncs.
    - Enforce rate limits and permissions.
    - Show retry state and last failure reason.
    - Audit every refresh and retry.

37. [ ] Add tracking exception taxonomy.
    - Support no tracking update, GPS offline, GPS stale, late pickup risk, late delivery risk, missed appointment, detention risk, route deviation, temperature exception, driver unreachable, carrier non-responsive, customer escalation, and STLoads sync failure.
    - Keep exception names stable and documented.
    - Map exceptions to row severity and saved views.
    - Add tests for exception classification.

38. [ ] Add stale tracking detection.
    - Define stale thresholds by customer, carrier, mode, priority, and shipment status.
    - Mark stale tracking automatically.
    - Create or update tracking tasks when configured.
    - Add tests for stale state boundaries.

39. [ ] Add late pickup risk detection.
    - Detect pickup risk from appointment time, current location, ETA, check-call freshness, and carrier responsiveness.
    - Surface risk reason in row and inspector.
    - Create escalation or task when configured.
    - Add tests for risk classification.

40. [ ] Add late delivery risk detection.
    - Detect delivery risk from appointment time, current location, ETA, route progress, weather/provider signals when available, and check-call freshness.
    - Surface risk reason in row and inspector.
    - Create escalation or task when configured.
    - Add tests for risk classification.

41. [ ] Add detention risk detection.
    - Detect detention risk from arrival time, appointment window, dwell time, facility rules, and stop status.
    - Surface detention timer and risk state.
    - Link detention state to billing or accessorial workflows when available.
    - Add tests for dwell and timezone boundaries.

42. [ ] Add route deviation detection.
    - Compare latest location against expected route or milestone path when available.
    - Flag route deviation with confidence and source.
    - Avoid false positives when route data is unavailable.
    - Add tests for deviation thresholds.

43. [ ] Add temperature exception tracking.
    - Track reefer temperature status when equipment and integrations support it.
    - Show temperature readings, thresholds, source, and timestamp.
    - Flag out-of-range readings and sensor gaps.
    - Permission-gate customer-sensitive temperature history.

44. [ ] Add driver unreachable workflow.
    - Track failed contact attempts.
    - Escalate after configured attempt thresholds.
    - Create tasks when driver contact remains unresolved.
    - Preserve contact history in audit-safe form.

45. [ ] Add carrier non-responsive workflow.
    - Track carrier update request attempts and outcomes.
    - Escalate after configured thresholds.
    - Surface carrier non-response in saved views.
    - Link non-response to carrier performance reporting.

46. [ ] Add customer escalation workflow.
    - Track customer escalations related to tracking and ETA.
    - Require owner, reason, severity, and next action.
    - Surface escalations in saved views and inspector.
    - Audit escalation updates and resolution.

47. [ ] Add STLoads visibility issue workflow.
    - Detect failed publish, sync mismatch, stale visibility state, rejected updates, and portal update failures.
    - Link issues to STLoads loadboard records.
    - Allow retry where safe and permitted.
    - Audit every STLoads visibility action.

48. [ ] Add ETA confidence scoring.
    - Calculate confidence using data freshness, GPS source, check-call recency, route progress, appointment window, carrier responsiveness, and manual override state.
    - Show confidence in row and inspector.
    - Avoid overconfident scores when source data is missing.
    - Add tests for confidence mapping.

49. [ ] Add business-hours customer update SLA.
    - Calculate customer update deadlines using company and customer operating calendars.
    - Support timezone, weekend, holiday, and after-hours behavior.
    - Show due soon and overdue customer update states.
    - Add tests for calendar boundaries.

50. [ ] Add automated check-call reminders.
    - Generate reminders based on status, customer rules, carrier rules, stale tracking, appointment windows, and exception state.
    - Route reminders to users or queues.
    - Avoid duplicate reminders for the same condition.
    - Audit reminder generation.

51. [ ] Add route milestone validation.
    - Validate pickup, departure, in-transit, arrival, delivery, and closeout event order.
    - Reject impossible milestone transitions.
    - Surface correction workflow for authorized users.
    - Add tests for invalid milestone sequences.

52. [ ] Add multi-stop tracking support.
    - Track each stop with appointment, arrival, departure, location, ETA, and exception state.
    - Show stop-level timelines in the inspector.
    - Support filtering by next stop risk.
    - Keep multi-stop rows readable.

53. [ ] Add team handoff notes.
    - Allow tracking ownership handoff between users, teams, or shifts.
    - Require notes for high-risk, escalated, or customer-facing handoffs.
    - Show handoff history in the inspector.
    - Audit every handoff.

54. [ ] Add post-delivery tracking closeout.
    - Confirm delivered status, final location, delivery timestamp, POD requirement, customer update state, and unresolved exception state.
    - Block tracking closeout when required blockers remain open.
    - Link closeout readiness to Loads and Documents workflows.
    - Audit closeout actions.

55. [ ] Add tracking data quality checks.
    - Detect missing appointment windows, invalid timezones, orphaned tracking events, impossible locations, stale active loads, missing carrier contact, and invalid ETA.
    - Report data quality issues by company, customer, carrier, and queue.
    - Provide correction workflows for authorized users.
    - Add scheduled checks and tests for each quality rule.

56. [ ] Add integration failure queue.
    - Surface failed GPS provider syncs, STLoads sync failures, customer update delivery failures, carrier update failures, and webhook failures.
    - Show failure reason, retry eligibility, retry count, and next retry time.
    - Allow authorized retry or suppression.
    - Audit integration failure handling.

57. [ ] Add optional map panel.
    - Show permitted current locations and route context when map data is available.
    - Allow the map panel to collapse completely.
    - Never render fake or placeholder map points.
    - Keep table and inspector usable when map services fail.

58. [ ] Add tracking empty and no-results states.
    - Show true empty state only when backend returns no tracking records.
    - Show no-results state when filters hide available records.
    - Offer clear filters action.
    - Do not render demo or placeholder rows.

59. [ ] Add tracking loading states.
    - Distinguish initial load, refresh, pagination, inspector hydration, GPS refresh, map load, and mutation loading.
    - Keep loading copy short.
    - Prevent loading states from resizing columns.
    - Preserve accessibility labels.

60. [ ] Add tracking error states.
    - Handle permission denied, offline, stale data, backend unavailable, partial failure, rate limited, visibility provider unavailable, map unavailable, and related load unavailable.
    - Keep error messages operator-safe.
    - Provide scoped retry actions.
    - Avoid full-screen failure when existing data can remain visible.

61. [ ] Add permission-aware tracking UI.
    - Gate view, contact, update ETA, update location, check call, milestone, exception, customer update, export, retry, map, and admin controls.
    - Hide restricted data.
    - Disable restricted actions with clear reason where useful.
    - Add tests for permission-controlled rendering.

62. [ ] Add tracking tenant isolation enforcement.
    - Scope every tracking query and mutation by company.
    - Reject cross-company tracking access.
    - Prevent null-company bypass.
    - Add backend tests for cross-company read and write attempts.

63. [ ] Add tracking backend routes.
    - Add tracking list route.
    - Add tracking detail route.
    - Add tracking events route.
    - Add manual check-call create route.
    - Add ETA update route.
    - Add location update route.
    - Add exception create, update, and resolve routes.
    - Add GPS refresh and retry route.
    - Add customer update log route.
    - Add carrier update request route.
    - Add tracking export route.
    - Add tracking dashboard aggregate route.
    - Record all routes in `apiroutes.md`.

64. [ ] Add tracking route pagination and filters.
    - Support backend paging, sorting, search, status, customer, carrier, driver, owner, mode, date range, update age, ETA risk, GPS status, exception state, and STLoads visibility filters.
    - Use stable cursors.
    - Validate query parameters.
    - Add route contract tests.

65. [ ] Add tracking event contract.
    - Define tracking event types, sources, timestamps, actor metadata, related stop, related task, and related document fields.
    - Keep event names stable.
    - Preserve backward-compatible response fields.
    - Add contract tests.

66. [ ] Add tracking idempotency.
    - Require idempotency keys for check calls, ETA updates, location updates, milestone updates, customer updates, GPS retries, exception actions, and integration retries.
    - Detect duplicate retries.
    - Reject conflicting retries.
    - Add backend tests for retry behavior.

67. [ ] Add tracking concurrency control.
    - Use version or updated-at guards on tracking mutations.
    - Reject stale writes.
    - Show updated-by-another-user conflict state.
    - Add tests for conflict behavior.

68. [ ] Add tracking CSRF protection.
    - Require CSRF header for tracking mutations.
    - Exempt safe reads.
    - Return safe machine-readable errors.
    - Add middleware tests.

69. [ ] Add tracking rate limits.
    - Rate limit reads, writes, GPS refreshes, customer updates, carrier requests, exports, and integration retries separately.
    - Use user and company buckets.
    - Return retryable rate-limit errors.
    - Audit rate-limit events when useful.

70. [ ] Add tracking permissions policy.
    - Define permissions for read, contact, update ETA, update location, milestone update, check call, customer update, exception management, retry, export, map view, and admin.
    - Enforce permissions in backend routes.
    - Reflect permissions in UI controls.
    - Add tests for every permission.

71. [ ] Add tracking database indexes.
    - Index company, load, status, customer, carrier, driver, owner, pickup appointment, delivery appointment, last update, ETA, GPS status, exception state, and updated timestamp.
    - Add partial indexes for active, stale, no GPS, late risk, check call due, escalated, and STLoads visibility issue records.
    - Keep migrations idempotent.
    - Document query plan expectations.

72. [ ] Add tracking export controls.
    - Audit every export.
    - Enforce export permission.
    - Enforce row count and rate limits.
    - Prevent restricted contact, location, customer message, and financial fields from leaking into exports.

73. [ ] Add tracking CSV export.
    - Export the current filtered and sorted tracking result set.
    - Include only permitted columns.
    - Use stable column names.
    - Stream large exports without blocking the UI.

74. [ ] Add tracking sensitive data redaction.
    - Redact driver contact, restricted notes, customer message bodies, coordinates, financial fields, and provider credentials from logs and unauthorized responses.
    - Redact sensitive values in audit filters.
    - Add tests for redaction.
    - Document redaction policy.

75. [ ] Add responsive tracking layout.
    - Keep desktop tracking table dense.
    - Use horizontal scroll for wide table content.
    - Convert inspector to a full-height sheet on narrow screens.
    - Keep command bar usable on tablet and mobile.

76. [ ] Add tracking accessibility coverage.
    - Provide keyboard focus states.
    - Use accessible table semantics.
    - Provide labels for icon-only actions.
    - Meet contrast requirements in dark mode.

77. [ ] Add tracking user preference persistence.
    - Persist column visibility, density, saved view, sort, filters, inspector width, and map panel state per user.
    - Restore preferences from backend when available.
    - Fall back to local storage only when needed.
    - Provide reset to production defaults.

78. [ ] Add tracking observability.
    - Add structured logs for route, operation, company, actor, load id, tracking event id, correlation ID, result, and duration.
    - Track query latency, mutation failures, stale tracking count, no GPS count, late risk count, check-call due count, customer escalation count, GPS retry failures, and export failures.
    - Define alert thresholds.
    - Link metrics to operations runbook.

79. [ ] Add tracking monitoring alerts.
    - Alert on high error rate, slow tracking queries, GPS provider failure, STLoads visibility failure, stale tracking spike, late risk spike, customer escalation spike, failed customer updates, and failed exports.
    - Assign owners.
    - Define severity.
    - Document response steps.

80. [ ] Add tracking runbook.
    - Document common incidents and recovery actions.
    - Include auth failure, GPS provider failure, stale queue backlog, customer update failure, STLoads visibility failure, export failure, and database issue.
    - Include rollback steps.
    - Include smoke test commands.

81. [ ] Add tracking API contract versioning.
    - Version tracking list, detail, event, check-call, ETA, location, exception, retry, customer update, and export response contracts.
    - Preserve backward-compatible fields.
    - Document breaking-change rules.
    - Add contract tests for older supported responses.

82. [ ] Add tracking multi-tab and multi-user behavior.
    - Handle the same user editing tracking data in two tabs.
    - Handle two users editing the same tracking record.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

83. [ ] Add tracking feature degradation policy.
    - Define behavior when GPS provider data is unavailable.
    - Define behavior when map services are unavailable.
    - Define behavior when customer update delivery is unavailable.
    - Keep unaffected tracking workflows usable.

84. [ ] Add tracking archival policy.
    - Define when delivered and closed tracking records leave active views.
    - Keep archived tracking records searchable for authorized users.
    - Exclude archived tracking records from active views by default.
    - Preserve audit history after archival.

85. [ ] Add tracking retention policy.
    - Define retention windows for tracking events, GPS pings, check calls, customer updates, exports, attachments, and audit rows.
    - Align retention with company and compliance requirements.
    - Prevent unauthorized hard deletion.
    - Document retention behavior.

86. [ ] Add tracking API route documentation.
    - Document list, detail, events, check-call, ETA, location, milestones, exceptions, GPS retry, customer update, carrier request, exports, aggregates, and map routes in `apiroutes.md`.
    - Include request methods, auth requirements, permissions, query parameters, and response shapes.
    - Mark routes that still need implementation.
    - Keep route names consistent with existing Saber TMS API style.

87. [ ] Add tracking API integration tests.
    - Test authenticated and unauthenticated access.
    - Test tenant isolation on every route.
    - Test permissions for read, contact, check-call, ETA, location, milestone, exception, retry, export, and admin actions.
    - Test invalid inputs, rate limits, and conflict responses.

88. [ ] Add tracking frontend interaction tests.
    - Test saved views, filters, sorting, selection, inspector, check-call, ETA update, exception resolution, task creation, GPS retry, customer update, export, and map collapse.
    - Test empty, loading, error, partial failure, and permission-restricted states.
    - Test keyboard navigation.
    - Test responsive layout.

89. [ ] Add tracking smoke tests.
    - Verify the Tracking tab loads for an authenticated user.
    - Verify the list route returns data scoped to the company.
    - Verify check-call, ETA update, exception resolution, and GPS retry actions.
    - Verify unauthenticated tracking routes are rejected.

90. [ ] Add tracking migration rollback plan.
    - Document rollback for tracking tables, events, indexes, GPS pings, check calls, customer updates, exceptions, and notification links.
    - Keep rollback compatible with production data safety.
    - Identify irreversible migration steps.
    - Require migration verification before deployment.

91. [ ] Add tracking production readiness review.
    - Verify no demo data, fake map points, placeholder ETA, or placeholder tracking records appear.
    - Verify all routes are documented.
    - Verify tests, smoke checks, tenant isolation, permissions, observability, and rollback are complete.
    - Require signoff before the Tracking tab is considered production ready.

92. [ ] Add tracking provider configuration.
    - Configure supported GPS, ELD, telematics, carrier portal, and visibility providers by company.
    - Store provider credentials only in approved secret storage.
    - Show provider health without exposing credentials.
    - Audit provider configuration changes.

93. [ ] Add tracking provider health dashboard.
    - Show provider status, last successful sync, recent failures, retry backlog, and affected loads.
    - Filter health by provider and company.
    - Link provider failures to affected tracking records.
    - Alert when provider failure exceeds threshold.

94. [ ] Add geofence configuration.
    - Support facility geofences for pickup, delivery, yards, cross-docks, and customer locations.
    - Validate geofence radius, coordinates, and company ownership.
    - Use geofences for arrival, departure, dwell, and detention detection.
    - Audit geofence changes.

95. [ ] Add geofence event detection.
    - Detect enter and exit events for configured geofences.
    - Link geofence events to route milestones.
    - Reject impossible or duplicate geofence events.
    - Add tests for boundary and duplicate event behavior.

96. [ ] Add customer visibility sharing rules.
    - Define which tracking fields can be shared with each customer.
    - Restrict driver contact, coordinates, notes, financial data, and internal exception details by policy.
    - Apply sharing rules to customer updates, exports, and future customer portal responses.
    - Add tests for customer-specific visibility rules.

97. [ ] Add tracking privacy and consent controls.
    - Document what driver, contact, location, and device data is collected and displayed.
    - Restrict personal data access by role and company policy.
    - Support masking of driver phone, email, and precise coordinates where required.
    - Audit access to sensitive tracking data.

98. [ ] Add proof-of-location trust scoring.
    - Score location trust by source type, timestamp, provider, GPS accuracy, manual override state, and event consistency.
    - Flag low-trust location updates.
    - Avoid using low-trust data for automatic milestone completion without policy approval.
    - Add tests for trust score mapping.

99. [ ] Add manual override governance.
    - Require reason codes for manual ETA, location, milestone, and exception overrides.
    - Show manual override state in the inspector and audit trail.
    - Restrict high-impact overrides by permission.
    - Report override frequency by user, company, and carrier.

100. [ ] Add driver mobile integration contract.
    - Define inbound events from driver mobile tools for location, arrival, departure, photos, signatures, and notes.
    - Validate identity, company, load assignment, timestamp, and event order.
    - Reject duplicate or stale mobile events.
    - Document mobile event routes in `apiroutes.md` when implemented.

101. [ ] Add carrier portal tracking contract.
    - Define inbound carrier portal events for ETA, location, check call, documents, exceptions, and contact updates.
    - Validate carrier access to the related load.
    - Audit carrier-submitted tracking changes.
    - Reject cross-company or unassigned carrier updates.

102. [ ] Add inbound webhook tracking contract.
    - Accept provider webhooks with signature verification.
    - Validate event IDs, timestamps, load references, provider identity, and company mapping.
    - Handle retries idempotently.
    - Record failed webhook events for review.

103. [ ] Add outbound tracking event publishing.
    - Publish events for tracking updated, ETA changed, exception created, exception resolved, milestone completed, customer update sent, GPS failed, and tracking closed.
    - Include tenant-safe payloads with stable event IDs.
    - Support retry, dead-letter handling, and idempotent consumers.
    - Document event contracts in `apiroutes.md` or integration documentation.

104. [ ] Add tracking dependency map.
    - Mark dependencies on Loads, Tasks, Documents, Loadboards, auth, notifications, customer updates, provider integrations, database migrations, and map services.
    - Identify which dependencies block v1 release.
    - Keep dependency labels visible in the implementation tracker.
    - Update dependencies when route contracts or workflow ownership changes.

105. [ ] Add tracking v1 cut line.
    - Separate required production scope from later enterprise hardening.
    - Mark every Tracking tab item as v1, v1 blocker, hardening, or later.
    - Require explicit approval before moving a blocker out of v1.
    - Keep the cut line visible during implementation and release planning.

106. [ ] Add tracking role matrix documentation.
    - Document which roles can view, contact, update ETA, update location, mark milestones, create check calls, manage exceptions, retry integrations, export, manage provider settings, and manage geofences.
    - Align UI controls with backend permission enforcement.
    - Add permission test coverage for every role/action pair.
    - Record the matrix in production documentation.

107. [ ] Add tracking performance targets.
    - Define maximum acceptable list load time, filter response time, sort response time, mutation latency, inspector hydration time, map load time, GPS retry response time, and export generation time.
    - Define tested maximum active tracking volume and event history size.
    - Add load tests for common tracking views and high-volume event histories.
    - Block production readiness when performance targets are not met.

108. [ ] Add tracking operator acceptance script.
    - Walk through active tracking review, stale tracking resolution, check call creation, ETA update, milestone update, exception escalation, exception resolution, customer update, task creation, GPS retry, export, and audit verification.
    - Include dispatcher, tracking specialist, supervisor, and admin workflows.
    - Record expected results for each step.
    - Require business acceptance before production release.

109. [ ] Add tracking negative test script.
    - Verify cross-company access fails.
    - Verify unauthorized contact, ETA, location, milestone, exception, retry, export, provider, and geofence actions fail.
    - Verify stale writes fail.
    - Verify duplicate GPS, webhook, check-call, and exception events are handled idempotently.
    - Verify exports and customer updates redact restricted fields.

110. [ ] Add tracking post-deploy monitoring checklist.
    - Monitor tracking route error rates, query latency, mutation failures, stale tracking spikes, no GPS spikes, GPS provider failures, customer update failures, STLoads visibility failures, and export failures after release.
    - Define first-hour and first-day review windows.
    - Assign owners for monitoring response.
    - Record post-deploy findings in release documentation.

111. [ ] Add tracking deletion policy.
    - Define whether tracking events, GPS pings, check calls, exceptions, and customer updates can ever be hard-deleted.
    - Prefer correction, cancel, suppress, or archive workflows over hard deletion.
    - Restrict hard deletion to authorized administrative or compliance workflows if supported.
    - Audit every delete, correction, suppression, and archive action.

112. [ ] Add tracking disaster recovery validation.
    - Verify tracking records, events, GPS pings, check calls, customer updates, exceptions, provider settings, geofences, attachments, and audit logs restore correctly from backups.
    - Define recovery time and recovery point targets.
    - Run restore validation before production readiness signoff.
    - Document disaster recovery procedure and evidence.

113. [ ] Add tracking source-of-truth priority rules.
    - Define priority when GPS, carrier portal, driver mobile, manual check call, provider webhook, and customer-facing update data disagree.
    - Show source and confidence for the active tracking state.
    - Preserve conflicting source data in history.
    - Add tests for source conflict resolution.

114. [ ] Add tracking correction workflow.
    - Allow authorized users to correct bad tracking events without deleting history.
    - Require reason, actor, timestamp, original value, and corrected value.
    - Show corrections in the inspector and audit trail.
    - Prevent corrections from bypassing tenant isolation or permission rules.

115. [ ] Add customer notification templates.
    - Provide approved templates for late risk, ETA change, delivered, missed appointment, exception update, and tracking restored notifications.
    - Support customer-specific template rules where required.
    - Redact restricted fields before sending.
    - Audit template usage and notification delivery.

116. [ ] Add provider cost controls.
    - Limit excessive GPS refreshes, paid provider calls, customer update sends, and webhook retries.
    - Track provider call volume by company, provider, user, and route.
    - Surface cost-control denials with safe operator messaging.
    - Alert when usage exceeds configured thresholds.

117. [ ] Add tracking replay and backfill process.
    - Reprocess tracking events after provider outage, webhook failure, migration, or delayed data delivery.
    - Preserve event idempotency during replay.
    - Report replay success, skipped events, conflicts, and failures.
    - Audit every replay and backfill run.

118. [ ] Add tracking legal hold support.
    - Prevent deletion, archive cleanup, retention purge, or destructive correction for tracking records tied to claims, disputes, audits, or litigation.
    - Show legal hold state only to authorized users.
    - Audit hold creation, update, and release.
    - Add tests for retention and deletion behavior under legal hold.

119. [ ] Add map privacy mode.
    - Show city/state or geofence-level approximation instead of precise coordinates for restricted users, customers, or roles.
    - Apply privacy mode consistently to map, table, inspector, exports, and customer updates.
    - Prevent precise coordinate leaks through tooltips, URLs, logs, or exports.
    - Add tests for privacy-mode rendering and response redaction.
