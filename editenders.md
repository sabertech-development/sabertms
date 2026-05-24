# EDI Tenders Completion Tasks

1. [ ] Build the production EDI tenders table shell.
    - Render real backend tender data only.
    - Use a dense full-width table with sticky header.
    - Support horizontal scrolling without layout breakage.
    - Preserve dark professional styling consistent with Saber TMS.

2. [ ] Add tender table column set.
    - Include tender ID, customer, trading partner, status, response deadline, time remaining, origin, destination, pickup window, delivery window, mode, equipment, weight, commodity, rate or expected revenue, margin estimate, capacity state, pricing state, duplicate or conflict state, EDI/API state, owner, and last update.
    - Hide permission-restricted columns when the user lacks access.
    - Keep labels terse and operator-facing.
    - Prevent columns from collapsing into unreadable widths.

3. [ ] Add EDI tender saved views.
    - Provide New Tenders, Pending Review, Auto-Accept Eligible, Needs Pricing, Needs Capacity, Rejected, Accepted, Expiring Soon, Failed Responses, and Duplicate / Conflict.
    - Support custom user saved views.
    - Persist selected view per user.
    - Keep saved views compact and easy to scan.

4. [ ] Add EDI tender command bar.
    - Include search, status filter, customer filter, partner filter, date range, response deadline filter, lane filter, mode filter, exception filter, refresh, export, and Create Task.
    - Disable actions the user cannot perform.
    - Keep controls compact.
    - Preserve filter state in the URL.

5. [ ] Add EDI tender search behavior.
    - Search by tender ID, customer, trading partner, origin, destination, lane, commodity, reference number, EDI control number, related load, and owner.
    - Debounce search input.
    - Prevent broad empty searches unless filtered.
    - Add tests for search URL behavior.

6. [ ] Add advanced EDI tender filters.
    - Filter by status, customer, trading partner, owner, response deadline, pickup window, delivery window, lane, mode, equipment, commodity, pricing state, capacity state, duplicate state, validation state, EDI/API state, and exception state.
    - Show active filter chips.
    - Allow clearing individual filters.
    - Keep filters permission-aware.

7. [ ] Add stable EDI tender sorting.
    - Sort by tender ID, customer, partner, status, response deadline, time remaining, pickup window, delivery window, rate, margin, pricing state, capacity state, EDI/API state, owner, and last update.
    - Use deterministic tie breakers.
    - Persist sort in URL and user preferences.
    - Reject invalid sort tokens server-side.

8. [ ] Add EDI tender pagination or virtualization.
    - Keep large tender queues responsive.
    - Preserve selected tender during refresh and pagination.
    - Use stable backend cursors.
    - Avoid layout jumps while loading more rows.

9. [ ] Add tender row severity styling.
    - Mark expiring soon, expired, validation failed, duplicate conflict, pricing required, capacity required, response failed, partner rejected response, and canceled tenders.
    - Use restrained color and strong contrast.
    - Keep row text readable in dark mode.
    - Add tests for severity class mapping.

10. [ ] Add EDI tender selection model.
    - Select one tender for inspector details.
    - Preserve selection after refresh when the tender still exists.
    - Clear selection safely when the tender disappears.
    - Support keyboard movement through tender rows.

11. [ ] Add EDI tender keyboard navigation.
    - Arrow through tender rows.
    - Press Enter to open the inspector.
    - Press Escape to close the inspector.
    - Prevent shortcuts from stealing focus inside inputs.

12. [ ] Add right-side tender inspector.
    - Show tender summary, customer and partner details, route and stops, shipment requirements, pricing and revenue details, capacity check, duplicate/conflict analysis, raw and parsed payload views, validation errors, related load, response history, audit trail, and actions.
    - Keep the inspector scrollable.
    - Make the inspector responsive on tablet and mobile.
    - Show no-selection state without placeholder records.

13. [ ] Add tender summary inspector section.
    - Show tender ID, status, customer, trading partner, response deadline, time remaining, owner, source, created timestamp, updated timestamp, and related load state.
    - Display missing required data clearly.
    - Keep labels short.
    - Hide restricted fields without permission.

14. [ ] Add customer and trading partner section.
    - Show customer name, trading partner identity, partner account, contact, communication channel, and integration state.
    - Restrict partner and contact details by permission.
    - Link to partner configuration when permitted.
    - Handle missing partner records safely.

15. [ ] Add route and stop details.
    - Show origin, destination, pickup window, delivery window, timezone, stop sequence, facility details, and appointment requirements.
    - Support multi-stop tenders.
    - Validate event and stop ordering.
    - Keep route details readable in the inspector.

16. [ ] Add shipment requirements section.
    - Show mode, equipment, weight, commodity, dimensions, temperature requirements, hazmat flags, accessorials, references, and special instructions.
    - Permission-gate restricted instructions.
    - Highlight requirements that block auto-accept.
    - Add tests for requirement parsing.

17. [ ] Add pricing and revenue section.
    - Show tendered rate, expected revenue, fuel, accessorials, margin estimate, pricing status, and pricing notes where permitted.
    - Hide financial data from unauthorized users.
    - Link pricing review state to tender actions.
    - Avoid placeholder or estimated values without source.

18. [ ] Add capacity check section.
    - Show lane capacity, carrier availability, equipment availability, internal constraints, and capacity review state.
    - Link capacity blockers to tasks where available.
    - Keep capacity state source visible.
    - Handle unavailable capacity data safely.

19. [ ] Add duplicate and conflict analysis.
    - Detect duplicate tenders by customer, partner, reference, lane, pickup window, delivery window, and payload identifiers.
    - Show likely duplicate or conflicting tender records.
    - Allow authorized users to resolve duplicate state.
    - Add tests for duplicate and conflict classification.

20. [ ] Add raw EDI payload view.
    - Show raw inbound payload only to authorized users.
    - Redact sensitive fields where required.
    - Preserve line wrapping and segment readability.
    - Audit every raw payload view.

21. [ ] Add parsed payload view.
    - Show parsed tender fields, segment mapping, control numbers, validation state, and parser version.
    - Highlight fields with validation errors.
    - Keep parsed values tied to source segments where available.
    - Add tests for parsed view permissions.

22. [ ] Add validation errors section.
    - Show missing required fields, invalid dates, invalid locations, invalid equipment, invalid partner mapping, invalid rate fields, duplicate references, and payload parsing issues.
    - Provide correction actions when permitted.
    - Keep error messages operator-safe.
    - Link validation errors to response blocking state.

23. [ ] Add related load section.
    - Show related load when the tender has been accepted or linked.
    - Link to the load when permitted.
    - Show load creation state and rollback state when relevant.
    - Prevent cross-company load links.

24. [ ] Add response history section.
    - Show accept, reject, hold, counter/request change, retry, partner acknowledgment, partner rejection, cancellation, and update response events.
    - Include actor, source, timestamp, channel, control number, and result.
    - Redact restricted payload details.
    - Sort by backend timestamp.

25. [ ] Add tender audit trail.
    - Show tender mutations, parsing events, validation events, pricing actions, capacity actions, response actions, retry actions, duplicate resolution, and load creation.
    - Include actor, route, operation, timestamp, correlation ID, and source.
    - Redact sensitive values.
    - Add audit tests.

26. [ ] Add accept tender action.
    - Allow authorized users to accept eligible tenders.
    - Validate deadline, status, duplicate state, validation state, pricing state, capacity state, and permission before accepting.
    - Use idempotency keys for retryable writes.
    - Audit every accept attempt and result.

27. [ ] Add reject tender action.
    - Allow authorized users to reject eligible tenders.
    - Require reason code and optional safe notes.
    - Use idempotency keys for retryable writes.
    - Audit every reject attempt and result.

28. [ ] Add counter or request-change action.
    - Support counter or change request only when partner integration supports it.
    - Validate permitted fields and response deadline.
    - Track partner acknowledgment or rejection.
    - Audit every request-change attempt.

29. [ ] Add tender hold action.
    - Allow authorized users to place a tender on hold.
    - Require hold reason and owner.
    - Prevent hold from hiding expiring deadline risk.
    - Audit hold and release actions.

30. [ ] Add tender owner assignment action.
    - Assign or reassign tender owner.
    - Track assignment actor, timestamp, and reason when available.
    - Notify assigned owner when configured.
    - Audit every owner change.

31. [ ] Add pricing review request action.
    - Create pricing review state or task for tenders needing rate validation.
    - Link pricing review outcome to accept eligibility.
    - Notify pricing queue when configured.
    - Audit pricing request and resolution.

32. [ ] Add capacity review request action.
    - Create capacity review state or task for tenders needing coverage validation.
    - Link capacity review outcome to accept eligibility.
    - Notify capacity queue when configured.
    - Audit capacity request and resolution.

33. [ ] Add create load from tender action.
    - Create a load from an accepted tender.
    - Map tender stops, requirements, references, customer, partner, rate, and instructions safely.
    - Use idempotency to prevent duplicate loads.
    - Audit load creation and related tender state.

34. [ ] Add link existing load action.
    - Link a tender to an existing load when permitted.
    - Validate company, customer, lane, references, and status compatibility.
    - Prevent duplicate or unsafe links.
    - Audit link and unlink actions.

35. [ ] Add mark duplicate action.
    - Allow authorized users to mark a tender as duplicate.
    - Require duplicate target or reason.
    - Preserve original tender history.
    - Audit duplicate decisions.

36. [ ] Add validation exception resolution action.
    - Allow authorized users to correct or resolve tender validation exceptions.
    - Require reason and preserve original payload values.
    - Update accept eligibility after resolution.
    - Audit every correction.

37. [ ] Add failed response retry action.
    - Retry eligible failed EDI/API responses.
    - Enforce rate limits and permissions.
    - Show retry state and last failure reason.
    - Audit every retry.

38. [ ] Add tender export action.
    - Export the current filtered and sorted tender result set.
    - Include only permitted columns.
    - Redact restricted payload, contact, pricing, and financial fields.
    - Audit every export.

39. [ ] Add tender task creation action.
    - Create tasks from pricing required, capacity required, expiring soon, validation failed, duplicate conflict, failed response, partner rejection, and cancellation review.
    - Link created tasks to the tender.
    - Prevent duplicate active tasks for the same unresolved condition.
    - Audit task creation source.

40. [ ] Add internal tender notes.
    - Allow authorized users to add internal notes to tenders.
    - Redact sensitive values where required.
    - Hide restricted notes from unauthorized users.
    - Audit note creation and deletion when supported.

41. [ ] Add tender lifecycle state machine.
    - Define statuses for received, parsed, validation failed, pending review, pricing required, capacity required, auto-accept eligible, accepted, rejected, response sent, response failed, acknowledged, canceled, updated, duplicate, and closed.
    - Reject invalid backend transitions.
    - Show only legal next actions in the UI.
    - Add tests for allowed and rejected transitions.

42. [ ] Add inbound tender received workflow.
    - Record inbound tender receipt with source, partner, control number, payload hash, timestamp, and correlation ID.
    - Detect malformed inbound messages.
    - Store raw payload according to retention policy.
    - Audit inbound receipt.

43. [ ] Add tender parsing workflow.
    - Parse inbound EDI/API payloads into normalized tender records.
    - Track parser version and parse result.
    - Preserve raw-to-parsed field mapping where possible.
    - Route parse failures to validation or dead-letter workflow.

44. [ ] Add tender validation workflow.
    - Validate required fields, customer mapping, partner mapping, locations, dates, timezones, equipment, mode, references, rate fields, and duplicate conditions.
    - Produce field-level validation errors.
    - Block unsafe accept or response actions when validation fails.
    - Add tests for validation rules.

45. [ ] Add pricing-required workflow.
    - Identify tenders needing pricing review by customer, lane, rate, contract, margin threshold, accessorials, or missing rate.
    - Route pricing-required tenders to saved view and task workflow.
    - Prevent auto-accept until pricing rules pass.
    - Audit pricing decision.

46. [ ] Add capacity-required workflow.
    - Identify tenders needing capacity review by lane, equipment, date, carrier coverage, market condition, or internal capacity rules.
    - Route capacity-required tenders to saved view and task workflow.
    - Prevent auto-accept until capacity rules pass.
    - Audit capacity decision.

47. [ ] Add auto-accept rules.
    - Configure auto-accept by customer, partner, lane, mode, equipment, margin, capacity, validation state, and deadline.
    - Require explicit permission to manage rules.
    - Audit rule creation, update, deletion, and execution.
    - Prevent auto-accept when blockers exist.

48. [ ] Add auto-reject rules.
    - Configure auto-reject by customer, partner, lane, mode, equipment, margin, capacity, validation failure, blackout dates, or unsupported requirements.
    - Require explicit permission to manage rules.
    - Audit rule creation, update, deletion, and execution.
    - Require safe rejection reason codes.

49. [ ] Add lane and customer rules.
    - Support customer-specific and lane-specific tender handling rules.
    - Include deadline rules, pricing rules, capacity rules, response channel rules, and load creation rules.
    - Validate rule conflicts.
    - Audit rule changes.

50. [ ] Add tender response SLA.
    - Track response deadlines and time remaining.
    - Mark expiring soon and expired tenders.
    - Alert on high-priority or customer-critical expiring tenders.
    - Add tests for deadline boundaries.

51. [ ] Add business-hours deadline logic.
    - Calculate tender response deadlines using partner, customer, and company business calendars where applicable.
    - Support weekends, holidays, timezones, and after-hours rules.
    - Show deadline source and timezone.
    - Add tests for business-calendar behavior.

52. [ ] Add tender update versioning.
    - Track tender updates and revisions from customers or partners.
    - Preserve previous version values.
    - Show changed fields in inspector.
    - Prevent stale accept or reject actions against superseded versions.

53. [ ] Add tender cancellation handling.
    - Process inbound tender cancellations.
    - Update tender and related load state safely.
    - Notify owner or queue when cancellation affects accepted or active load.
    - Audit cancellation processing.

54. [ ] Add partner acknowledgment tracking.
    - Track outbound response sent, partner acknowledged, partner rejected response, and acknowledgment timeout.
    - Link acknowledgment to control numbers and response payloads.
    - Surface failed or missing acknowledgments in saved views.
    - Add tests for acknowledgment state mapping.

55. [ ] Add raw payload retention policy.
    - Define retention windows for raw payloads, parsed payloads, acknowledgments, response payloads, and parser logs.
    - Prevent unauthorized hard deletion.
    - Support legal or audit hold where needed.
    - Document cleanup behavior.

56. [ ] Add payload replay and backfill.
    - Reprocess inbound and outbound tender messages after parser changes, provider outage, webhook failure, or migration.
    - Preserve idempotency during replay.
    - Report replay success, skipped messages, conflicts, and failures.
    - Audit every replay and backfill run.

57. [ ] Add tender dead-letter queue.
    - Store failed inbound and outbound messages that cannot be processed safely.
    - Show failure reason, retry eligibility, retry count, and next retry time.
    - Allow authorized retry, suppression, or correction.
    - Audit dead-letter handling.

58. [ ] Add load creation rollback.
    - Define rollback behavior when load creation from tender partially fails.
    - Prevent orphaned loads, duplicate loads, or accepted tenders without related load state.
    - Record rollback attempts and outcomes.
    - Add tests for load creation failure scenarios.

59. [ ] Add trading partner status and health.
    - Show partner connection state, last inbound, last outbound, failed messages, acknowledgment delays, and retry backlog.
    - Filter partner health by customer and partner.
    - Link partner failures to affected tenders.
    - Alert when partner health exceeds failure threshold.

60. [ ] Add trading partner isolation enforcement.
    - Scope tender access by company and permitted trading partner.
    - Reject cross-company and unauthorized partner access.
    - Prevent null-partner bypass.
    - Add backend tests for unauthorized partner access.

61. [ ] Add permission-aware tender UI.
    - Gate view, raw payload, pricing, margin, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation correction, response retry, load creation, export, rules, and partner admin controls.
    - Hide restricted data.
    - Disable restricted actions with clear reason where useful.
    - Add tests for permission-controlled rendering.

62. [ ] Add tender tenant isolation enforcement.
    - Scope every tender query and mutation by company.
    - Reject cross-company tender access.
    - Prevent null-company bypass.
    - Add backend tests for cross-company read and write attempts.

63. [ ] Add EDI tender backend routes.
    - Add tender list route.
    - Add tender detail route.
    - Add tender events and history route.
    - Add accept route.
    - Add reject route.
    - Add hold route.
    - Add assign owner route.
    - Add pricing review request route.
    - Add capacity review request route.
    - Add duplicate resolution route.
    - Add validation resolution route.
    - Add response retry route.
    - Add raw payload view route.
    - Add parsed payload view route.
    - Add tender export route.
    - Add partner status and health route.
    - Add tender dashboard aggregate route.
    - Record all routes in `apiroutes.md`.

64. [ ] Add EDI tender route pagination and filters.
    - Support backend paging, sorting, search, status, customer, trading partner, owner, deadline, date range, lane, mode, equipment, pricing state, capacity state, duplicate state, validation state, and EDI/API state filters.
    - Use stable cursors.
    - Validate query parameters.
    - Add route contract tests.

65. [ ] Add tender event contract.
    - Define event types, sources, timestamps, actor metadata, partner metadata, control numbers, related load, related task, and payload reference fields.
    - Keep event names stable.
    - Preserve backward-compatible response fields.
    - Add contract tests.

66. [ ] Add EDI tender idempotency.
    - Require idempotency keys for accept, reject, hold, assign, pricing request, capacity request, duplicate resolution, validation correction, response retry, load creation, and task creation.
    - Detect duplicate retries.
    - Reject conflicting retries.
    - Add backend tests for retry behavior.

67. [ ] Add EDI tender concurrency control.
    - Use version or updated-at guards on tender mutations.
    - Reject stale writes.
    - Show superseded-by-update conflict state.
    - Add tests for conflict behavior.

68. [ ] Add EDI tender CSRF protection.
    - Require CSRF header for tender mutations.
    - Exempt safe reads.
    - Return safe machine-readable errors.
    - Add middleware tests.

69. [ ] Add EDI tender rate limits.
    - Rate limit reads, writes, response retries, payload views, exports, rule changes, and replay actions separately.
    - Use user, company, and partner buckets where needed.
    - Return retryable rate-limit errors.
    - Audit rate-limit events when useful.

70. [ ] Add EDI tender permissions policy.
    - Define permissions for read, raw payload, pricing, margin, accept, reject, hold, assign, pricing review, capacity review, duplicate resolution, validation correction, retry, load creation, rules, partner admin, export, and admin.
    - Enforce permissions in backend routes.
    - Reflect permissions in UI controls.
    - Add tests for every permission.

71. [ ] Add EDI tender database indexes.
    - Index company, customer, trading partner, status, response deadline, owner, pickup window, delivery window, lane, mode, equipment, validation state, pricing state, capacity state, duplicate state, EDI/API state, and updated timestamp.
    - Add partial indexes for new, expiring soon, failed response, validation failed, duplicate conflict, pricing required, and capacity required tenders.
    - Keep migrations idempotent.
    - Document query plan expectations.

72. [ ] Add EDI tender export controls.
    - Audit every export.
    - Enforce export permission.
    - Enforce row count and rate limits.
    - Prevent restricted payload, contact, pricing, margin, and financial fields from leaking into exports.

73. [ ] Add EDI tender CSV export.
    - Export the current filtered and sorted tender result set.
    - Include only permitted columns.
    - Use stable column names.
    - Stream large exports without blocking the UI.

74. [ ] Add EDI tender sensitive data redaction.
    - Redact credentials, raw payload secrets, restricted instructions, contact data, pricing, margin, and financial fields from logs and unauthorized responses.
    - Redact sensitive values in audit filters.
    - Add tests for redaction.
    - Document redaction policy.

75. [ ] Add responsive EDI tender layout.
    - Keep desktop tender table dense.
    - Use horizontal scroll for wide table content.
    - Convert inspector to a full-height sheet on narrow screens.
    - Keep command bar usable on tablet and mobile.

76. [ ] Add EDI tender accessibility coverage.
    - Provide keyboard focus states.
    - Use accessible table semantics.
    - Provide labels for icon-only actions.
    - Meet contrast requirements in dark mode.

77. [ ] Add EDI tender user preference persistence.
    - Persist column visibility, density, saved view, sort, filters, and inspector width per user.
    - Restore preferences from backend when available.
    - Fall back to local storage only when needed.
    - Provide reset to production defaults.

78. [ ] Add EDI tender observability.
    - Add structured logs for route, operation, company, actor, tender id, partner id, control number, correlation ID, result, and duration.
    - Track query latency, mutation failures, tender deadline misses, response failures, validation failures, duplicate count, dead-letter count, replay failures, partner acknowledgment delays, and export failures.
    - Define alert thresholds.
    - Link metrics to operations runbook.

79. [ ] Add EDI tender monitoring alerts.
    - Alert on high error rate, slow tender queries, inbound failure spike, outbound response failure spike, deadline miss spike, validation failure spike, duplicate spike, dead-letter backlog, partner acknowledgment delays, failed exports, and replay failures.
    - Assign owners.
    - Define severity.
    - Document response steps.

80. [ ] Add EDI tender runbook.
    - Document common incidents and recovery actions.
    - Include auth failure, partner outage, inbound parsing failure, outbound response failure, deadline miss, dead-letter backlog, replay failure, export failure, and database issue.
    - Include rollback steps.
    - Include smoke test commands.

81. [ ] Add EDI tender API contract versioning.
    - Version tender list, detail, event, raw payload, parsed payload, accept, reject, retry, load creation, partner health, and export response contracts.
    - Preserve backward-compatible fields.
    - Document breaking-change rules.
    - Add contract tests for older supported responses.

82. [ ] Add EDI tender multi-tab and multi-user behavior.
    - Handle the same user editing a tender in two tabs.
    - Handle two users acting on the same tender.
    - Surface conflict and refresh behavior.
    - Add tests for stale update handling.

83. [ ] Add EDI tender feature degradation policy.
    - Define behavior when partner health is unavailable.
    - Define behavior when pricing data is unavailable.
    - Define behavior when capacity data is unavailable.
    - Define behavior when response delivery is unavailable.
    - Keep unaffected tender workflows usable.

84. [ ] Add EDI tender archival policy.
    - Define when accepted, rejected, canceled, duplicate, and closed tenders leave active views.
    - Keep archived tenders searchable for authorized users.
    - Exclude archived tenders from active views by default.
    - Preserve audit history after archival.

85. [ ] Add EDI tender legal and audit hold.
    - Prevent deletion, archive cleanup, retention purge, or destructive correction for tenders tied to claims, disputes, audits, billing issues, or litigation.
    - Show hold state only to authorized users.
    - Audit hold creation, update, and release.
    - Add tests for retention and deletion behavior under hold.

86. [ ] Add EDI tender API route documentation.
    - Document list, detail, events, accept, reject, hold, assign, pricing review, capacity review, duplicate resolution, validation resolution, response retry, raw payload, parsed payload, exports, partner health, aggregates, rules, replay, and dead-letter routes in `apiroutes.md`.
    - Include request methods, auth requirements, permissions, query parameters, and response shapes.
    - Mark routes that still need implementation.
    - Keep route names consistent with existing Saber TMS API style.

87. [ ] Add EDI tender API integration tests.
    - Test authenticated and unauthenticated access.
    - Test tenant and trading partner isolation on every route.
    - Test permissions for read, payload, pricing, accept, reject, retry, load creation, rules, partner admin, export, and admin actions.
    - Test invalid inputs, rate limits, idempotency, and conflict responses.

88. [ ] Add EDI tender frontend interaction tests.
    - Test saved views, filters, sorting, selection, inspector, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation correction, response retry, load creation, export, and raw payload permissions.
    - Test empty, loading, error, partial failure, and permission-restricted states.
    - Test keyboard navigation.
    - Test responsive layout.

89. [ ] Add EDI tender smoke tests.
    - Verify the EDI / Tenders tab loads for an authenticated user.
    - Verify the list route returns data scoped to company and partner permissions.
    - Verify accept, reject, hold, retry, and export actions.
    - Verify unauthenticated tender routes are rejected.

90. [ ] Add EDI tender operator acceptance script.
    - Walk through new tender review, validation exception, pricing review, capacity review, accept, reject, response retry, load creation, duplicate resolution, export, and audit verification.
    - Include operator, supervisor, pricing, capacity, and admin workflows.
    - Record expected results for each step.
    - Require business acceptance before production release.

91. [ ] Add EDI tender negative test script.
    - Verify cross-company access fails.
    - Verify unauthorized payload, pricing, margin, accept, reject, retry, export, rule, and partner admin actions fail.
    - Verify stale writes fail.
    - Verify duplicate inbound and outbound messages are handled idempotently.
    - Verify exports and payload views redact restricted fields.

92. [ ] Add EDI tender migration rollback plan.
    - Document rollback for tender tables, events, indexes, payload storage, response records, partner mappings, rules, dead-letter records, and load creation links.
    - Keep rollback compatible with production data safety.
    - Identify irreversible migration steps.
    - Require migration verification before deployment.

93. [ ] Add EDI tender dependency map.
    - Mark dependencies on Loads, Tasks, Documents, Loadboards, auth, notifications, pricing, capacity, partner integrations, payload storage, database migrations, and exports.
    - Identify which dependencies block v1 release.
    - Keep dependency labels visible in the implementation tracker.
    - Update dependencies when route contracts or workflow ownership changes.

94. [ ] Add EDI tender v1 cut line.
    - Separate required production scope from later enterprise hardening.
    - Mark every EDI / Tenders item as v1, v1 blocker, hardening, or later.
    - Require explicit approval before moving a blocker out of v1.
    - Keep the cut line visible during implementation and release planning.

95. [ ] Add EDI tender role matrix documentation.
    - Document which roles can view, view raw payload, view pricing, view margin, accept, reject, hold, assign, request pricing, request capacity, resolve validation, resolve duplicate, retry responses, create loads, manage rules, manage partners, export, replay, and manage dead-letter records.
    - Align UI controls with backend permission enforcement.
    - Add permission test coverage for every role/action pair.
    - Record the matrix in production documentation.

96. [ ] Add EDI tender performance targets.
    - Define maximum acceptable list load time, filter response time, sort response time, mutation latency, inspector hydration time, raw payload load time, partner health load time, response retry time, and export generation time.
    - Define tested maximum tender volume, payload size, event history size, and dead-letter backlog.
    - Add load tests for common tender views and high-volume payload histories.
    - Block production readiness when performance targets are not met.

97. [ ] Add EDI tender post-deploy monitoring checklist.
    - Monitor tender route error rates, query latency, mutation failures, inbound failures, outbound response failures, deadline misses, validation failures, duplicate spikes, dead-letter backlog, partner acknowledgment delays, replay failures, and export failures after release.
    - Define first-hour and first-day review windows.
    - Assign owners for monitoring response.
    - Record post-deploy findings in release documentation.

98. [ ] Add EDI tender deletion policy.
    - Define whether tenders, payloads, responses, events, notes, and dead-letter records can ever be hard-deleted.
    - Prefer correction, cancel, suppress, archive, or retention workflows over hard deletion.
    - Restrict hard deletion to authorized administrative or compliance workflows if supported.
    - Audit every delete, correction, suppression, and archive action.

99. [ ] Add EDI tender disaster recovery validation.
    - Verify tenders, raw payloads, parsed payloads, responses, acknowledgments, events, partner mappings, rules, dead-letter records, load creation links, notes, and audit logs restore correctly from backups.
    - Define recovery time and recovery point targets.
    - Run restore validation before production readiness signoff.
    - Document disaster recovery procedure and evidence.

100. [ ] Add EDI tender production readiness review.
    - Verify no demo tenders, fake payloads, placeholder rates, or placeholder partner records appear.
    - Verify all routes are documented.
    - Verify tests, smoke checks, tenant isolation, trading partner isolation, permissions, observability, and rollback are complete.
    - Require signoff before the EDI / Tenders tab is considered production ready.

101. [ ] Add EDI message type separation.
    - Explicitly distinguish inbound 204 tenders, outbound 990 responses, 214 shipment status updates, 997 acknowledgments, and 999 acknowledgments.
    - Route each message type through the correct parser, validator, workflow, and audit path.
    - Prevent tender actions from using the wrong message type contract.
    - Document message ownership in `apiroutes.md` or integration documentation.

102. [ ] Add partner-specific EDI contract profiles.
    - Define required segments, optional segments, code mappings, validation overrides, response rules, and acknowledgment requirements per trading partner.
    - Version partner profiles.
    - Validate incoming and outgoing messages against the active partner profile.
    - Audit profile creation, update, activation, and rollback.

103. [ ] Add EDI control number reconciliation.
    - Track ISA, GS, ST, BGN, and partner-specific control numbers where applicable.
    - Detect duplicate, missing, out-of-sequence, or mismatched control numbers.
    - Link acknowledgments and responses back to the correct inbound or outbound message.
    - Add tests for duplicate and missing control number handling.

104. [ ] Add functional acknowledgment tracking.
    - Track 997 and 999 acknowledgments for inbound and outbound EDI documents where required.
    - Record accepted, accepted-with-errors, rejected, missing, and late acknowledgment states.
    - Surface acknowledgment issues in saved views and partner health.
    - Audit acknowledgment processing and retries.

105. [ ] Add tender expiration auto-action rules.
    - Define whether expired tenders auto-reject, move to exception, require manual close, or remain visible by partner/customer rule.
    - Prevent unsafe auto-action when validation, pricing, capacity, or integration state is unresolved.
    - Audit every expiration auto-action and skipped auto-action.
    - Add tests for deadline and business-calendar behavior.

106. [ ] Add EDI sandbox and certification mode.
    - Support partner certification workflows separate from production traffic.
    - Mark sandbox tenders and messages clearly.
    - Prevent sandbox messages from creating production loads or production customer updates.
    - Track certification test cases, expected results, and partner signoff.

107. [ ] Add EDI mapping version history.
    - Track which map, parser, validator, and partner profile version processed each tender and response.
    - Preserve mapping version metadata in tender history.
    - Support comparison of parsed output across mapping versions during testing or replay.
    - Audit mapping activation, rollback, and replay usage.

108. [ ] Add 824 application advice handling.
    - Process partner 824 application advice messages when supported.
    - Distinguish syntax acknowledgments from business-level warnings and rejections.
    - Link 824 results to the related tender, response, or outbound message.
    - Surface 824 warnings and rejections in saved views, partner health, and audit history.

109. [ ] Add EDI ownership boundary documentation.
    - Define whether 210 invoice messages belong to Accounting, EDI / Tenders, Documents, or a shared integration layer.
    - Define whether 214 shipment status messages belong to Tracking, EDI / Tenders, or a shared integration layer.
    - Document ownership for parsing, display, retry, audit, monitoring, and route documentation.
    - Record cross-tab route dependencies in `apiroutes.md` or integration documentation.

110. [ ] Add VAN, SFTP, and API transport monitoring.
    - Monitor VAN mailbox, SFTP, AS2, API, webhook, and other configured EDI transport channels separately from business message processing.
    - Track connection failures, authentication failures, mailbox backlog, file pickup delays, API failures, and transport retry queues.
    - Link transport failures to affected partners and tenders.
    - Alert when transport health exceeds failure thresholds.

111. [ ] Add partner cutover plan.
    - Define steps for moving each trading partner from sandbox or certification to production.
    - Include credential validation, profile activation, test case signoff, monitoring window, rollback plan, and owner approval.
    - Prevent production traffic until required cutover checks pass.
    - Record cutover evidence and partner signoff.

112. [ ] Add production message reprocessing approval flow.
    - Require supervisor or admin approval before replaying or backfilling production EDI messages.
    - Show affected partner, message count, date range, message types, and risk before approval.
    - Audit approval, execution, skipped messages, conflicts, and failures.
    - Prevent unauthorized production reprocessing.

113. [ ] Add sanitized EDI test fixture library.
    - Store sanitized partner payload samples for 204, 990, 997, 999, 824, and other supported message types.
    - Include accepted, rejected, malformed, duplicate, partner-specific, and edge-case fixtures.
    - Prevent real credentials, customer secrets, driver data, financial secrets, and restricted payloads from entering fixtures.
    - Use fixtures in parser, validator, replay, and contract tests.

114. [ ] Add EDI parser fuzz and negative testing.
    - Test malformed segments, missing loops, bad date formats, invalid codes, duplicate control numbers, oversized payloads, unsupported message types, and partner-specific invalid combinations.
    - Verify parser failures are safe, logged, and routed to validation or dead-letter workflows.
    - Verify malformed payloads cannot bypass tenant, partner, or permission checks.
    - Add regression coverage for every critical parser failure mode.
