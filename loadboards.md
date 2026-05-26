# Load Boards Completion Tasks















1. Add bulk retry for selected retryable failures with per-record validation, result counts, and partial failure reporting.

2. Add bulk queue for publish for selected eligible loads with per-record validation and audit logging.

3. Add bulk withdraw for selected eligible records with confirmation, permission checks, and idempotency.

4. Add bulk export for the current filtered Load Boards view with permission checks, audit logging, and row limits.

5. Add Operational Health indicators for STLoads API reachability, last successful push, last webhook received, failed event count, queue depth, average push latency, credentials validity, and database sync health.

6. Add degraded-state handling when STLoads is unreachable while keeping existing Saber load board state visible and marked stale.

7. Add credential-health handling for missing, invalid, expired, or permission-denied STLoads credentials.

8. Add queue-depth warnings when outbound handoffs exceed configured operational thresholds.

9. Add latency warnings when STLoads push or webhook processing exceeds configured thresholds.

10. Add stale-data indicators when board state has not refreshed inside the configured freshness window.

11. Add permission gates for read board state, push loads, withdraw loads, close loads, retry failed sync, export board data, and view financial/rate fields.

12. Hide rate, margin, and financial values from users without financial permissions.

13. Hide admin technical details from users without support/admin permissions.

14. Ensure every row, action, filter, and export is company-scoped and cannot expose another company's STLoads records.

15. Add operator-facing status copy such as Ready to post, Posted, Waiting for STLoads, Needs rate, Missing equipment, Push failed, Retry available, Booked on STLoads, Withdrawn, and Closed.

16. Replace visible machine codes such as stloads_push_queued, loadboard_source_id, sync_error_id, webhook_event_type, and validation_failed with plain English labels.

17. Add empty states for no handoffs, no queued posts, no sync errors, no webhook events, and no matching filtered records without showing fake data.

18. Add loading states for initial load, refresh, pagination, inspector hydration, bulk action processing, export, and retry.

19. Add error states for permission denied, STLoads unavailable, backend unavailable, stale data, rate limited, validation failed, conflict, and partial failure.

20. Preserve current rows and selected inspector context during refresh failures when usable data already exists.

21. Add conflict handling when a load board record changes on STLoads while an operator is taking action in Saber.

22. Add idempotency-key enforcement for push, queue, withdraw, close, requeue, retry, and bulk mutation routes.

23. Add CSRF protection for all browser-origin mutation routes in the Load Boards tab.

24. Add rate limits for load board read routes, mutation routes, retry routes, bulk routes, and export routes.

25. Add audit logging for every load board read export, push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk action.

26. Add structured observability events for load board route, operation, company, actor, load id, STLoads record id, correlation id, result, retryable state, and duration.

27. Add metrics for handoff latency, mutation failures, webhook processing failures, queued handoff count, retry count, stale handoff count, and STLoads availability.

28. Add alerts for STLoads unavailable, webhook failures, push failures, queue backlog, stale handoffs, credential failures, and repeated retry failures.

29. Add a backend read model for Saber-owned STLoads handoff state instead of querying raw provider payloads directly from the UI.

30. Add backend route for listing STLoads handoffs with filters, sorting, company scope, permissions, and cursor pagination.

31. Add backend route for retrieving one STLoads handoff with summary, timeline, retry history, related load, related tasks, and admin-only technical metadata.

32. Add backend route for listing sync errors with filters, sorting, company scope, permissions, and cursor pagination.

33. Add backend route for resolving sync errors with idempotency, audit logging, and permission checks.

34. Add backend route for retrying sync errors with idempotency, retryability validation, audit logging, and operator-safe result messages.

35. Add backend route for listing webhook events with filters, sorting, company scope, permissions, and cursor pagination.

36. Add backend route for retrying failed webhook processing where retry is safe and supported.

37. Add backend route for load board operational health with STLoads reachability, queue depth, webhook freshness, credential state, and last sync timestamps.

38. Add backend route for load board export with filters, permission checks, row limits, redaction, and audit logging.

39. Add backend action routes for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk operations.

40. Record all Load Boards browser routes and backend API routes in apiroutes.md as each task is implemented.

41. Ensure STLoads remains the load board of record and Saber does not directly mutate STLoads database tables.

42. Ensure Saber writes outbound handoff records before calling STLoads and writes completion/failure events after STLoads responds.

43. Ensure inbound STLoads webhooks update Saber load board state, carrier assignment state, task state, notifications, and audit trail where applicable.

44. Add reconciliation behavior to detect mismatches between Saber load board state and STLoads current state.

45. Add reconciliation tasks for missing remote records, missing local records, status drift, duplicate remote records, and failed close/withdraw state.

46. Add a reconciliation view or saved filter for records needing operator review.

47. Add plain-English reconciliation actions for accept STLoads state, resend Saber state, mark resolved, and create follow-up task.

48. Add responsive layout that keeps desktop as dense tables with an inspector, tablet as wrapped command bars with tables, and mobile as horizontally scrollable operational tables.

49. Ensure the Load Boards tab scrolls naturally and does not trap the operator in rail-heavy fixed panels.

50. Add keyboard navigation for table rows, filters, inspector controls, retry actions, and bulk selection.

51. Add accessible labels, focus-visible states, table headers, selected-row state, status announcements, and error announcements.

52. Ensure dark-theme borders, text contrast, status chips, buttons, and focus states are legible without making the UI look playful.

53. Use compact icons for refresh, export, retry, open, filter, columns, and inspector controls where appropriate.

54. Add column visibility preferences for the handoffs, sync errors, and webhook events tables.

55. Add density preference for compact and standard operator table spacing.

56. Persist selected saved view, filters, sort, density, visible columns, inspector width, and panel state per user.

57. Add reset-to-default controls for Load Boards preferences.

58. Add route-safe URL state for filters, saved view, selected record, sort, cursor, and inspector state.

59. Add clear filter chips and clear-all behavior without resetting the selected saved view unless explicitly requested.

60. Add confirmation flows for withdraw, close, bulk withdraw, bulk close, dismiss error, and destructive reconciliation choices.

61. Add disabled-action reason text for missing permission, missing load data, already posted, already withdrawn, already closed, not retryable, stale state, and STLoads unavailable.

62. Add optimistic UI only for safe actions where rollback can restore the exact prior row and inspector state.

63. Add rollback behavior for failed optimistic actions, permission failures, validation failures, conflicts, rate limits, and network failures.

64. Add tests for operator-facing copy so visible rows do not expose raw machine codes in normal user mode.

65. Add tests for permission-gated financial fields, admin technical details, mutation buttons, and export.

66. Add tests for filters, sorting, pagination, saved views, column preferences, density, and URL state.

67. Add tests for empty, loading, error, stale, partial failure, and degraded STLoads states.

68. Add backend tests for company scoping across handoffs, sync errors, webhook events, health, export, and mutation routes.

69. Add backend tests for idempotency behavior on push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions.

70. Add backend tests for STLoads unavailable, credential failure, provider rejection, timeout, conflict, duplicate request, and retry exhaustion.

71. Add contract tests for Saber-to-STLoads push, queue, withdraw, close, and requeue payloads.

72. Add webhook contract tests for STLoads booked, cancelled, closed, message, status update, rate response, and document update events.

73. Add export tests for permission checks, filters, redaction, row limits, and audit log creation.

74. Add migration tests or schema checks for load board handoff, sync error, webhook event, reconciliation, and audit tables.

75. Add production runbook documentation for STLoads outage, push failures, webhook backlog, credential failure, duplicate remote loads, and reconciliation drift.

76. Add post-deploy smoke checks for Load Boards page load, health route, handoffs route, sync errors route, webhook events route, and one safe read-only filtered query.

77. Add release blockers for failed route docs, missing company scope, missing idempotency, missing audit log, exposed raw payloads, demo data, broken permissions, failed tests, and failed Code Engine smoke test.

78. Add acceptance criteria that the Load Boards tab can manage STLoads handoffs end to end without exposing computer-speak to operators or bypassing STLoads as the load board of record.

79. Add carrier response workflow for STLoads offers, counteroffers, accept, reject, expired responses, duplicate carrier interest, and operator follow-up state.

80. Add carrier response table columns for carrier, offer amount, response type, response time, expiration, related load, related message, and next action.

81. Add carrier response inspector details with response history, message thread link, carrier profile link, load link, task link, and decision audit.

82. Add posting rules that define which loads can post automatically, which require operator approval, which require manager approval, and which are never postable.

83. Add posting rule enforcement before queue, push, requeue, and bulk publish actions.

84. Add rate visibility policy for posting with rate, posting without rate, masked rate, minimum visible rate, and customer-specific rate display rules.

85. Add margin guardrail checks before posting any visible rate to STLoads.

86. Add customer contract guardrail checks before publishing rate, lane, equipment, or accessorial details to STLoads.

87. Add company policy guardrail checks for minimum margin, maximum exposure, restricted lanes, restricted equipment, and approval-required customers.

88. Add fraud and carrier safety indicators for blocked carriers, do-not-use carriers, insurance status, authority status, carrier identity state, and carrier risk flags.

89. Add carrier safety blocking behavior that prevents accepting unsafe carrier responses unless an authorized override is recorded.

90. Add board lifecycle SLA rules for queued, posted, failed, stale, booked, withdrawn, and closed records.

91. Add lifecycle escalation tasks when queued, posted, failed, or stale records exceed configured SLA thresholds.

92. Add cross-board readiness boundaries so the Load Boards tab treats STLoads as the current board of record without hard-coding UI, models, or routes in a way that prevents future board providers.

93. Add provider abstraction labels for board provider, provider record id, provider status, provider route target, and provider health while keeping STLoads as the only active provider.

94. Add message handoff from STLoads carrier messages into Saber with load link, carrier link, task link, unread state, and operator assignment.

95. Add message handoff filters for unread, needs response, carrier response, internal follow-up, load-specific, and failed message processing.

96. Add duplicate posting prevention that blocks multiple active STLoads posts for the same Saber load unless an explicit requeue or approved repost workflow is used.

97. Add duplicate detection across Saber load id, load number, lane, customer reference, pickup window, delivery window, and STLoads provider record id.

98. Add audit evidence capture for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions that records what the operator saw before taking action.

99. Add redacted pre-action snapshot storage for visible status, validation state, selected records, confirmation text, operator id, company, timestamp, and correlation id.

100. Add emergency stop control that disables all outgoing STLoads pushes, queues, withdraws, closes, requeues, retries, and bulk mutations without taking Saber TMS offline.

101. Add emergency stop status banner in the Load Boards tab when outbound STLoads mutations are disabled.

102. Add admin-only emergency stop audit log with actor, reason, enabled state, disabled state, timestamp, and correlation id.

103. Add backfill/import workflow for existing STLoads records so historical board records can be linked, reconciled, or marked external-only in Saber.

104. Add backfill/import validation for duplicate loads, missing Saber load links, unsupported statuses, missing carrier data, missing customer data, and stale records.

105. Add data retention policy for handoff payloads, webhook events, sync errors, reconciliation records, redacted technical metadata, and audit snapshots.

106. Add retention enforcement jobs or documented retention controls for Load Boards operational data.

107. Add support diagnostics bundle for one load board record with handoff id, provider record id, correlation ids, timestamps, retry trail, redacted request metadata, redacted response metadata, and current state.

108. Add admin-only support diagnostics export with redaction, permission checks, audit logging, and expiration.

109. Add operator language review so statuses, actions, filters, errors, confirmations, and empty states avoid route names, database names, provider codes, and raw validation keys.

110. Add consistent operator state taxonomy for Ready, Needs review, Waiting, Posted, Booked, Failed, Retry available, Withdrawn, Closed, Stale, and Disabled.

111. Add route documentation for carrier responses, posting rules, rate visibility policy, carrier safety, lifecycle SLA, message handoff, duplicate prevention, emergency stop, backfill/import, retention, and support diagnostics as each route is implemented.

112. Add legal and compliance controls that define which load board data may be shared externally, which fields require approval, and which fields are never published.

113. Add posting approval evidence for customer details, lane details, rate details, equipment details, and document visibility.

114. Add legal hold behavior for disputed loads, disputed postings, carrier disputes, customer disputes, and regulator-reviewed load board records.

115. Add tender-to-board rules that prevent posting private tender loads when the customer contract forbids public board exposure.

116. Add tender source indicators for customer tender, EDI tender, manual load, imported load, recovered load, and STLoads-origin record.

117. Add customer-specific posting profiles for full detail posting, masked pickup/delivery, masked customer, no visible rate, approval-required posting, and no-public-board posting.

118. Add customer posting profile enforcement before push, queue, requeue, bulk publish, and template-based posting.

119. Add lane confidentiality rules that mask exact pickup and delivery addresses until carrier approval or another configured workflow state.

120. Add location visibility options for city/state only, city/state/zip, approximate pickup area, approximate delivery area, and full address after booking.

121. Add capacity strategy workflow for preferred carrier first, internal carrier pool first, spot-post after timeout, public board after approval, and no-public-board loads.

122. Add capacity strategy timing rules that move eligible loads from internal coverage to STLoads posting only after configured thresholds.

123. Add approval workflow for low margin, high value, restricted customer, hazmat, cross-border, sensitive freight, unusual equipment, and exception-based posting.

124. Add manager approval actions with approve, reject, request changes, expire approval, and audit trail.

125. Add reputation protection checks that block stale loads, duplicate loads, bad rates, impossible appointment windows, incomplete equipment, incomplete contact details, and invalid lane data.

126. Add carrier engagement analytics for views, offers, messages, response time, accepted rate versus posted rate, rejected offers, expired offers, and lane response quality.

127. Add board performance analytics for lane performance, time to cover, failed post rate, repost rate, withdrawal rate, booking quality, and provider response latency.

128. Add dispute evidence snapshots for posted details at time of carrier view, carrier offer, carrier acceptance, withdrawal, close, and dispute creation.

129. Add security review controls for outbound STLoads calls, including allowlisted base URL, SSRF protection, request timeout, payload size limits, response size limits, and redacted logging.

130. Add webhook security controls for signature verification, timestamp tolerance, replay protection, payload size limits, event id deduplication, and malformed payload rejection.

131. Add operational override workflow with required reason, permission checks, optional dual approval, override expiry, and visible override state.

132. Add dangerous override controls for blocked carrier acceptance, low-margin posting, restricted customer posting, public posting of private tender loads, and stale load reposting.

133. Add notification rules for posted load offer, carrier message, booking, failure, stale status, webhook error, approval request, approval decision, and reconciliation issue.

134. Add notification preferences for dispatcher, load owner, manager, accounting, admin, and support recipients.

135. Add data freshness contract that defines fresh, stale, delayed, out of sync, failed, unknown, and provider unavailable states.

136. Add UI display rules for freshness states across overview metrics, handoff rows, inspector, webhook events, sync errors, health panels, and exports.

137. Add provider outage mode that defines which actions are queued, blocked, hidden, or read-only when STLoads is unavailable.

138. Add outage recovery behavior that rechecks credentials, drains queued actions, retries safe failures, marks unsafe failures for review, and records recovery audit events.

139. Add acceptance criteria that Load Boards protects customer contracts, carrier safety, company reputation, and operator clarity before allowing any public board action.

140. Add dependency labels to each Load Boards task so migrations, backend routes, middleware, frontend UI, tests, docs, and deployment checks are sequenced correctly.

141. Add owner labels to each Load Boards task for frontend, backend, database, middleware, DevOps, QA, docs, security, operations, and business review.

142. Add risk labels to each Load Boards task for security, financial, compliance, data exposure, external provider, migration, production deploy, and operator workflow impact.

143. Add v1 production scope markers that separate first-release requirements from later hardening work.

144. Add definition-of-done criteria requiring route documentation, tests, no demo data, plain-English operator copy, company scoping, permission checks, audit behavior, and smoke coverage where applicable.

145. Add release signoff checklist requiring engineering, operations, security, and business or dispatcher signoff before Load Boards production deployment.
