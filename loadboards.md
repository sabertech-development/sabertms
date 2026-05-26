# Load Boards Completion Tasks

1. Add empty states for no handoffs, no queued posts, no sync errors, no webhook events, and no matching filtered records without showing fake data.
2. Add loading states for initial load, refresh, pagination, inspector hydration, bulk action processing, export, and retry.
3. Add error states for permission denied, STLoads unavailable, backend unavailable, stale data, rate limited, validation failed, conflict, and partial failure.
4. Preserve current rows and selected inspector context during refresh failures when usable data already exists.
5. Add conflict handling when a load board record changes on STLoads while an operator is taking action in Saber.
6. Add idempotency-key enforcement for push, queue, withdraw, close, requeue, retry, and bulk mutation routes.
7. Add CSRF protection for all browser-origin mutation routes in the Load Boards tab.
8. Add rate limits for load board read routes, mutation routes, retry routes, bulk routes, and export routes.
9. Add audit logging for every load board read export, push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk action.
10. Add structured observability events for load board route, operation, company, actor, load id, STLoads record id, correlation id, result, retryable state, and duration.
11. Add metrics for handoff latency, mutation failures, webhook processing failures, queued handoff count, retry count, stale handoff count, and STLoads availability.
12. Add alerts for STLoads unavailable, webhook failures, push failures, queue backlog, stale handoffs, credential failures, and repeated retry failures.
13. Add a backend read model for Saber-owned STLoads handoff state instead of querying raw provider payloads directly from the UI.
14. Add backend route for listing STLoads handoffs with filters, sorting, company scope, permissions, and cursor pagination.
15. Add backend route for retrieving one STLoads handoff with summary, timeline, retry history, related load, related tasks, and admin-only technical metadata.
16. Add backend route for listing sync errors with filters, sorting, company scope, permissions, and cursor pagination.
17. Add backend route for resolving sync errors with idempotency, audit logging, and permission checks.
18. Add backend route for retrying sync errors with idempotency, retryability validation, audit logging, and operator-safe result messages.
19. Add backend route for listing webhook events with filters, sorting, company scope, permissions, and cursor pagination.
20. Add backend route for retrying failed webhook processing where retry is safe and supported.
21. Add backend route for load board operational health with STLoads reachability, queue depth, webhook freshness, credential state, and last sync timestamps.
22. Add backend route for load board export with filters, permission checks, row limits, redaction, and audit logging.
23. Add backend action routes for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk operations.
24. Record all Load Boards browser routes and backend API routes in apiroutes.md as each task is implemented.
25. Ensure STLoads remains the load board of record and Saber does not directly mutate STLoads database tables.
26. Ensure Saber writes outbound handoff records before calling STLoads and writes completion/failure events after STLoads responds.
27. Ensure inbound STLoads webhooks update Saber load board state, carrier assignment state, task state, notifications, and audit trail where applicable.
28. Add reconciliation behavior to detect mismatches between Saber load board state and STLoads current state.
29. Add reconciliation tasks for missing remote records, missing local records, status drift, duplicate remote records, and failed close/withdraw state.
30. Add a reconciliation view or saved filter for records needing operator review.
31. Add plain-English reconciliation actions for accept STLoads state, resend Saber state, mark resolved, and create follow-up task.
32. Add responsive layout that keeps desktop as dense tables with an inspector, tablet as wrapped command bars with tables, and mobile as horizontally scrollable operational tables.
33. Ensure the Load Boards tab scrolls naturally and does not trap the operator in rail-heavy fixed panels.
34. Add keyboard navigation for table rows, filters, inspector controls, retry actions, and bulk selection.
35. Add accessible labels, focus-visible states, table headers, selected-row state, status announcements, and error announcements.
36. Ensure dark-theme borders, text contrast, status chips, buttons, and focus states are legible without making the UI look playful.
37. Use compact icons for refresh, export, retry, open, filter, columns, and inspector controls where appropriate.
38. Add column visibility preferences for the handoffs, sync errors, and webhook events tables.
39. Add density preference for compact and standard operator table spacing.
40. Persist selected saved view, filters, sort, density, visible columns, inspector width, and panel state per user.
41. Add reset-to-default controls for Load Boards preferences.
42. Add route-safe URL state for filters, saved view, selected record, sort, cursor, and inspector state.
43. Add clear filter chips and clear-all behavior without resetting the selected saved view unless explicitly requested.
44. Add confirmation flows for withdraw, close, bulk withdraw, bulk close, dismiss error, and destructive reconciliation choices.
45. Add disabled-action reason text for missing permission, missing load data, already posted, already withdrawn, already closed, not retryable, stale state, and STLoads unavailable.
46. Add optimistic UI only for safe actions where rollback can restore the exact prior row and inspector state.
47. Add rollback behavior for failed optimistic actions, permission failures, validation failures, conflicts, rate limits, and network failures.
48. Add tests for operator-facing copy so visible rows do not expose raw machine codes in normal user mode.
49. Add tests for permission-gated financial fields, admin technical details, mutation buttons, and export.
50. Add tests for filters, sorting, pagination, saved views, column preferences, density, and URL state.
51. Add tests for empty, loading, error, stale, partial failure, and degraded STLoads states.
52. Add backend tests for company scoping across handoffs, sync errors, webhook events, health, export, and mutation routes.
53. Add backend tests for idempotency behavior on push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions.
54. Add backend tests for STLoads unavailable, credential failure, provider rejection, timeout, conflict, duplicate request, and retry exhaustion.
55. Add contract tests for Saber-to-STLoads push, queue, withdraw, close, and requeue payloads.
56. Add webhook contract tests for STLoads booked, cancelled, closed, message, status update, rate response, and document update events.
57. Add export tests for permission checks, filters, redaction, row limits, and audit log creation.
58. Add migration tests or schema checks for load board handoff, sync error, webhook event, reconciliation, and audit tables.
59. Add production runbook documentation for STLoads outage, push failures, webhook backlog, credential failure, duplicate remote loads, and reconciliation drift.
60. Add post-deploy smoke checks for Load Boards page load, health route, handoffs route, sync errors route, webhook events route, and one safe read-only filtered query.
61. Add release blockers for failed route docs, missing company scope, missing idempotency, missing audit log, exposed raw payloads, demo data, broken permissions, failed tests, and failed Code Engine smoke test.
62. Add acceptance criteria that the Load Boards tab can manage STLoads handoffs end to end without exposing computer-speak to operators or bypassing STLoads as the load board of record.
63. Add carrier response workflow for STLoads offers, counteroffers, accept, reject, expired responses, duplicate carrier interest, and operator follow-up state.
64. Add carrier response table columns for carrier, offer amount, response type, response time, expiration, related load, related message, and next action.
65. Add carrier response inspector details with response history, message thread link, carrier profile link, load link, task link, and decision audit.
66. Add posting rules that define which loads can post automatically, which require operator approval, which require manager approval, and which are never postable.
67. Add posting rule enforcement before queue, push, requeue, and bulk publish actions.
68. Add rate visibility policy for posting with rate, posting without rate, masked rate, minimum visible rate, and customer-specific rate display rules.
69. Add margin guardrail checks before posting any visible rate to STLoads.
70. Add customer contract guardrail checks before publishing rate, lane, equipment, or accessorial details to STLoads.
71. Add company policy guardrail checks for minimum margin, maximum exposure, restricted lanes, restricted equipment, and approval-required customers.
72. Add fraud and carrier safety indicators for blocked carriers, do-not-use carriers, insurance status, authority status, carrier identity state, and carrier risk flags.
73. Add carrier safety blocking behavior that prevents accepting unsafe carrier responses unless an authorized override is recorded.
74. Add board lifecycle SLA rules for queued, posted, failed, stale, booked, withdrawn, and closed records.
75. Add lifecycle escalation tasks when queued, posted, failed, or stale records exceed configured SLA thresholds.
76. Add cross-board readiness boundaries so the Load Boards tab treats STLoads as the current board of record without hard-coding UI, models, or routes in a way that prevents future board providers.
77. Add provider abstraction labels for board provider, provider record id, provider status, provider route target, and provider health while keeping STLoads as the only active provider.
78. Add message handoff from STLoads carrier messages into Saber with load link, carrier link, task link, unread state, and operator assignment.
79. Add message handoff filters for unread, needs response, carrier response, internal follow-up, load-specific, and failed message processing.
80. Add duplicate posting prevention that blocks multiple active STLoads posts for the same Saber load unless an explicit requeue or approved repost workflow is used.
81. Add duplicate detection across Saber load id, load number, lane, customer reference, pickup window, delivery window, and STLoads provider record id.
82. Add audit evidence capture for push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk actions that records what the operator saw before taking action.
83. Add redacted pre-action snapshot storage for visible status, validation state, selected records, confirmation text, operator id, company, timestamp, and correlation id.
84. Add emergency stop control that disables all outgoing STLoads pushes, queues, withdraws, closes, requeues, retries, and bulk mutations without taking Saber TMS offline.
85. Add emergency stop status banner in the Load Boards tab when outbound STLoads mutations are disabled.
86. Add admin-only emergency stop audit log with actor, reason, enabled state, disabled state, timestamp, and correlation id.
87. Add backfill/import workflow for existing STLoads records so historical board records can be linked, reconciled, or marked external-only in Saber.
88. Add backfill/import validation for duplicate loads, missing Saber load links, unsupported statuses, missing carrier data, missing customer data, and stale records.
89. Add data retention policy for handoff payloads, webhook events, sync errors, reconciliation records, redacted technical metadata, and audit snapshots.
90. Add retention enforcement jobs or documented retention controls for Load Boards operational data.
91. Add support diagnostics bundle for one load board record with handoff id, provider record id, correlation ids, timestamps, retry trail, redacted request metadata, redacted response metadata, and current state.
92. Add admin-only support diagnostics export with redaction, permission checks, audit logging, and expiration.
93. Add operator language review so statuses, actions, filters, errors, confirmations, and empty states avoid route names, database names, provider codes, and raw validation keys.
94. Add consistent operator state taxonomy for Ready, Needs review, Waiting, Posted, Booked, Failed, Retry available, Withdrawn, Closed, Stale, and Disabled.
95. Add route documentation for carrier responses, posting rules, rate visibility policy, carrier safety, lifecycle SLA, message handoff, duplicate prevention, emergency stop, backfill/import, retention, and support diagnostics as each route is implemented.
96. Add legal and compliance controls that define which load board data may be shared externally, which fields require approval, and which fields are never published.
97. Add posting approval evidence for customer details, lane details, rate details, equipment details, and document visibility.
98. Add legal hold behavior for disputed loads, disputed postings, carrier disputes, customer disputes, and regulator-reviewed load board records.
99. Add tender-to-board rules that prevent posting private tender loads when the customer contract forbids public board exposure.
100. Add tender source indicators for customer tender, EDI tender, manual load, imported load, recovered load, and STLoads-origin record.
101. Add customer-specific posting profiles for full detail posting, masked pickup/delivery, masked customer, no visible rate, approval-required posting, and no-public-board posting.
102. Add customer posting profile enforcement before push, queue, requeue, bulk publish, and template-based posting.
103. Add lane confidentiality rules that mask exact pickup and delivery addresses until carrier approval or another configured workflow state.
104. Add location visibility options for city/state only, city/state/zip, approximate pickup area, approximate delivery area, and full address after booking.
105. Add capacity strategy workflow for preferred carrier first, internal carrier pool first, spot-post after timeout, public board after approval, and no-public-board loads.
106. Add capacity strategy timing rules that move eligible loads from internal coverage to STLoads posting only after configured thresholds.
107. Add approval workflow for low margin, high value, restricted customer, hazmat, cross-border, sensitive freight, unusual equipment, and exception-based posting.
108. Add manager approval actions with approve, reject, request changes, expire approval, and audit trail.
109. Add reputation protection checks that block stale loads, duplicate loads, bad rates, impossible appointment windows, incomplete equipment, incomplete contact details, and invalid lane data.
110. Add carrier engagement analytics for views, offers, messages, response time, accepted rate versus posted rate, rejected offers, expired offers, and lane response quality.
111. Add board performance analytics for lane performance, time to cover, failed post rate, repost rate, withdrawal rate, booking quality, and provider response latency.
112. Add dispute evidence snapshots for posted details at time of carrier view, carrier offer, carrier acceptance, withdrawal, close, and dispute creation.
113. Add security review controls for outbound STLoads calls, including allowlisted base URL, SSRF protection, request timeout, payload size limits, response size limits, and redacted logging.
114. Add webhook security controls for signature verification, timestamp tolerance, replay protection, payload size limits, event id deduplication, and malformed payload rejection.
115. Add operational override workflow with required reason, permission checks, optional dual approval, override expiry, and visible override state.
116. Add dangerous override controls for blocked carrier acceptance, low-margin posting, restricted customer posting, public posting of private tender loads, and stale load reposting.
117. Add notification rules for posted load offer, carrier message, booking, failure, stale status, webhook error, approval request, approval decision, and reconciliation issue.
118. Add notification preferences for dispatcher, load owner, manager, accounting, admin, and support recipients.
119. Add data freshness contract that defines fresh, stale, delayed, out of sync, failed, unknown, and provider unavailable states.
120. Add UI display rules for freshness states across overview metrics, handoff rows, inspector, webhook events, sync errors, health panels, and exports.
121. Add provider outage mode that defines which actions are queued, blocked, hidden, or read-only when STLoads is unavailable.
122. Add outage recovery behavior that rechecks credentials, drains queued actions, retries safe failures, marks unsafe failures for review, and records recovery audit events.
123. Add acceptance criteria that Load Boards protects customer contracts, carrier safety, company reputation, and operator clarity before allowing any public board action.
124. Add dependency labels to each Load Boards task so migrations, backend routes, middleware, frontend UI, tests, docs, and deployment checks are sequenced correctly.
125. Add owner labels to each Load Boards task for frontend, backend, database, middleware, DevOps, QA, docs, security, operations, and business review.
126. Add risk labels to each Load Boards task for security, financial, compliance, data exposure, external provider, migration, production deploy, and operator workflow impact.
127. Add v1 production scope markers that separate first-release requirements from later hardening work.
128. Add definition-of-done criteria requiring route documentation, tests, no demo data, plain-English operator copy, company scoping, permission checks, audit behavior, and smoke coverage where applicable.
129. Add release signoff checklist requiring engineering, operations, security, and business or dispatcher signoff before Load Boards production deployment.
