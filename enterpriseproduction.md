# Enterprise Production Operations Tasks

This file is planning scope for the Saber TMS Operations tab. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

1. [ ] Add Command Center inline owner assignment.
   - Add a permission-gated action on selected Command Center rows to assign or reassign the accountable owner.
   - Persist the owner change through a real Operations mutation route with CSRF, idempotency, company scope, and audit.
   - Keep row selection, filters, and pagination state after the action completes.
   - Add frontend and backend tests for success, unauthorized, stale row, and audit behavior.
   - Record every new or changed route in `apiroutes.md`.

3. [ ] Add Command Center escalation action.
   - Add a permission-gated action to escalate selected blockers to the correct manager or owner queue.
   - Require escalation reason, severity, next action, and due time.
   - Prevent duplicate active escalations for the same source record and reason.
   - Add tests for duplicate blocking, owner resolution, permission denial, and audit.
   - Record every new or changed route in `apiroutes.md`.

4. [ ] Add Command Center snooze action.
   - Add a permission-gated action to snooze non-critical selected work until a specific time.
   - Block snooze for safety, compliance, security, billing hold, and customer-priority blockers where policy forbids it.
   - Show snoozed state in the queue and inspector without hiding the record from managers.
   - Add tests for blocked snooze categories, expiration, filtering, and audit.
   - Record every new or changed route in `apiroutes.md`.

5. [ ] Add Command Center request-update action.
   - Add a permission-gated action to request an update from the owner, carrier, document owner, tracking owner, or billing owner.
   - Store channel, requested party, due time, message template, and linked source record.
   - Rate-limit duplicate requests and show the last request in the inspector.
   - Add tests for rate limit, permissions, redaction, and audit.
   - Record every new or changed route in `apiroutes.md`.

6. [ ] Add Command Center resolve-exception action.
   - Add a permission-gated action to resolve selected exception rows with reason, resolution note, and evidence link.
   - Prevent resolution while required blockers remain open.
   - Update the queue, inspector, activity feed, and source module state consistently.
   - Add tests for blocker validation, permissions, idempotency, and audit.
   - Record every new or changed route in `apiroutes.md`.

7. [ ] Add Command Center retry-handoff action.
   - Add a permission-gated action to retry failed load board, document, EDI, tracking, or notification handoffs.
   - Require retry eligibility from the backend and show skipped or blocked records in plain English.
   - Prevent duplicate retry submission with idempotency and retry locks.
   - Add tests for retryable, skipped, blocked, failed, and audit states.
   - Record every new or changed route in `apiroutes.md`.

8. [ ] Add Command Center create-linked-task action.
   - Add a permission-gated action to create a Task from a selected Command Center row.
   - Pre-fill source module, source record, owner, due time, severity, and next action from the selected row.
   - Prevent duplicate open tasks for the same source record and reason.
   - Add tests for duplicate prevention, route linkage, permissions, and audit.
   - Record every new or changed route in `apiroutes.md`.

9. [ ] Add Command Center selected-row detail hydration.
   - Fetch detailed selected-row context from real activity, audit, related-record, and source-summary routes.
   - Show linked load, task, document, tracking, tender, LTL, customer, carrier, and location context when permitted.
   - Preserve redaction for restricted fields, private notes, margin, cost, precise coordinates, provider payloads, and audit internals.
   - Add tests for successful hydration, partial failure, permission redaction, and stale selection.
   - Record every new or changed route in `apiroutes.md`.

10. [ ] Add Command Center inspector activity section.
    - Show recent activity for the selected row with actor, time, action, source module, source route, and linked record.
    - Bound the activity count and provide a route-safe next-page path when more activity exists.
    - Use operator-facing copy only; do not print raw payloads or internal enum codes.
    - Add tests for ordering, redaction, empty state, and pagination.
    - Record every new or changed route in `apiroutes.md`.

11. [ ] Add Command Center inspector audit section.
    - Show permissioned audit evidence for the selected row with actor, operation, route, changed fields, reason, and correlation id.
    - Redact restricted values unless the user has the required audit permission.
    - Provide a safe audit export action only where permitted.
    - Add tests for permission denial, redaction, export gating, and audit route docs.
    - Record every new or changed route in `apiroutes.md`.

12. [ ] Add Command Center inspector related-records section.
    - Show linked records for the selected row grouped by Loads, Tasks, Tracking, Documents, EDI / Tenders, Load Boards, LTL Orders, Customers, Carriers, Shippers, Assets, and Locations.
    - Each link must use a browser route, not a raw API route.
    - Hide or redact links the user is not permitted to open.
    - Add tests for link generation, permission filtering, and no raw route display.
    - Record every new or changed route in `apiroutes.md`.

13. [ ] Add Command Center permitted-actions section.
    - Return the exact action list allowed for each selected row from the backend.
    - Disable blocked actions with plain-English reasons instead of silently hiding operationally relevant actions.
    - Require every visible action to have an implemented route or documented source-route handoff.
    - Add tests for allowed, disabled, hidden, unauthorized, and stale action states.
    - Record every new or changed route in `apiroutes.md`.

14. [ ] Add Command Center bulk row selection.
    - Support selecting one row, visible rows, and all rows matching the current backend filter.
    - Preserve selection across refresh and pagination only when source records still match the filter.
    - Show selected count, skipped count, and scope in the toolbar.
    - Add tests for selection persistence, clear behavior, pagination, and filter changes.
    - Record every new or changed route in `apiroutes.md`.

15. [ ] Add Command Center bulk action review.
    - Add a review modal before bulk assign, escalate, resolve, retry, request update, or create task actions.
    - Show affected, skipped, blocked, permission-denied, and stale records with plain-English reasons.
    - Require confirmation for risky actions and capture reason where policy requires it.
    - Add tests for review payloads, confirmation, blocked records, idempotency, and audit.
    - Record every new or changed route in `apiroutes.md`.

16. [ ] Add Command Center bulk action execution.
    - Execute confirmed bulk actions through real backend mutation routes with CSRF, idempotency, rate limits, and audit.
    - Return per-record results without failing the whole batch when some records are skipped.
    - Update queue, selected rows, inspector, and activity state after execution.
    - Add tests for partial success, retry safety, permission denial, and result rendering.
    - Record every new or changed route in `apiroutes.md`.

17. [ ] Add Command Center data freshness header.
    - Show last refreshed time, stale sources, degraded sources, and failed sources above the queue.
    - Use backend freshness data rather than browser-generated guesses.
    - Keep the copy short and operator-facing.
    - Add tests for fresh, stale, degraded, failed, and partial-refresh states.
    - Record every new or changed route in `apiroutes.md`.

18. [ ] Add Command Center refresh without selection loss.
    - Refresh command-center data without losing selected row, scroll position, filters, or visible inspector context when the row still exists.
    - Clear selection with a plain-English reason when the selected row no longer exists or no longer matches filters.
    - Prevent duplicate refresh requests while one is pending.
    - Add tests for preserved selection, cleared selection, pending state, and error recovery.
    - Record every new or changed route in `apiroutes.md`.

19. [ ] Add Command Center safe auto-refresh.
    - Add an optional auto-refresh policy that pauses during editing, bulk review, modal confirmation, or active keyboard navigation.
    - Keep auto-refresh bounded and company-scoped.
    - Show when auto-refresh is paused or degraded.
    - Add tests for pause, resume, stale data, and no duplicate requests.
    - Record every new or changed route in `apiroutes.md`.

20. [ ] Add Command Center role saved views.
    - Add role-based saved views for Dispatcher, Tracking, Documents, Billing, Manager, My Work, and All Operations.
    - Persist user-selected default view through the existing preferences or saved-view route family.
    - Prevent shared saved-view changes without the required permission.
    - Add tests for default view restore, shared-view denial, reset, and route query generation.
    - Record every new or changed route in `apiroutes.md`.

21. [ ] Add Command Center visible saved-view controls.
    - Expose saved-view controls in the Command Center toolbar without crowding the table.
    - Show active view, reset, save, update, and delete where permitted.
    - Keep controls keyboard accessible and responsive.
    - Add tests for toolbar layout, permission gating, and saved-view state changes.
    - Record every new or changed route in `apiroutes.md`.

22. [ ] Add Command Center SLA priority strip.
    - Add a compact SLA strip showing overdue, due soon, current, stale, and blocked counts.
    - Drive the counts from backend command-center response data.
    - Clicking a count must apply a route-backed filter without inventing browser-only rows.
    - Add tests for counts, filtering, empty counts, and stale/degraded source behavior.
    - Record every new or changed route in `apiroutes.md`.

23. [ ] Add Command Center business-hours SLA labels.
    - Show business-hours-aware due labels for pickup risk, delivery risk, tender response, document deadline, billing packet deadline, and carrier response.
    - Respect customer, facility, and company timezone rules where available.
    - Fall back safely when timezone data is missing.
    - Add tests for timezone conversion, missing timezone, due soon, overdue, and current labels.
    - Record every new or changed route in `apiroutes.md`.

24. [ ] Add Command Center SLA explanation details.
    - Show why each selected row has its SLA state using concise signals such as due time, business calendar, source module, and blocker state.
    - Redact restricted customer, carrier, billing, or audit details.
    - Keep explanations out of the table unless the row is selected.
    - Add tests for explanation generation, redaction, and empty/missing signal behavior.
    - Record every new or changed route in `apiroutes.md`.

25. [ ] Add Command Center manager lane.
    - Add a Manager view that prioritizes unassigned work, aging blockers, unresolved exceptions, high-value work, customer-priority work, and owner workload.
    - Require manager permission for manager-only fields and actions.
    - Show owner workload counts without exposing restricted record detail.
    - Add tests for manager permission, workload counts, filters, and redaction.
    - Record every new or changed route in `apiroutes.md`.

26. [ ] Add Command Center unassigned-work lane.
    - Add a lane or saved view focused on work with missing owner, fallback ownership, or manual assignment required.
    - Resolve `owner=me` and unassigned filters server-side.
    - Support direct owner assignment from this lane.
    - Add tests for owner resolution, unassigned filtering, assignment action, and audit.
    - Record every new or changed route in `apiroutes.md`.

27. [ ] Add Command Center blocker-aging lane.
    - Add a lane or saved view for blockers aging past policy thresholds.
    - Calculate age from backend timestamps and module policy.
    - Show escalation owner and next safe action.
    - Add tests for aging thresholds, module policy, escalation routing, and stale data.
    - Record every new or changed route in `apiroutes.md`.

28. [ ] Add Command Center keyboard row navigation.
    - Support Arrow Up, Arrow Down, Home, End, Enter, Space, and Escape behavior in the queue.
    - Keep focus visible and return focus after inspector actions or modal close.
    - Do not steal keys from inputs, selects, textareas, or editable controls.
    - Add tests for keyboard movement, selection, focus return, and input safety.
    - Record every new or changed route in `apiroutes.md`.

29. [ ] Add Command Center keyboard action shortcuts.
    - Add documented, permission-safe shortcuts for refresh, open view, assign owner, escalate, and clear selection.
    - Disable shortcuts while modals, forms, exports, or bulk review are active.
    - Show shortcuts through accessible labels or tooltips without adding verbose in-app help text.
    - Add tests for shortcut gating, focus safety, and action dispatch.
    - Record every new or changed route in `apiroutes.md`.

30. [ ] Add Command Center operational metrics panel.
    - Add compact metrics for total open, blockers, overdue, unassigned, stale, failed handoffs, missing documents, and billing holds.
    - Use backend response data only; do not synthesize browser-only counts.
    - Clicking each metric must apply the matching route-backed filter.
    - Add tests for metric counts, filter links, empty state, and permission redaction.
    - Record every new or changed route in `apiroutes.md`.

31. [ ] Add Command Center deployed smoke proof.
    - Add a no-local-server smoke pass for `/operations` that verifies Command Center render, metrics, tabs, filters, selection, inspector, actions, exports, and empty/degraded states.
    - Run against `PLAYWRIGHT_BASE_URL` with `PLAYWRIGHT_SKIP_WEB_SERVER=1`.
    - Fail on blank page, auth loop, raw API text, no-op buttons, WASM panic, 401/403/500 loops, or layout overlap.
    - Add smoke evidence to release documentation and tests.
    - Record every new or changed route in `apiroutes.md`.

32. [ ] Add Command Center LTL dependency smoke gate.
    - Ensure Command Center remains usable when LTL work is present, absent, stale, or degraded.
    - Fail the smoke when `/ltl-orders` is blank or crashes and Command Center links to it.
    - Show safe degraded copy when LTL API data is unavailable.
    - Add tests for LTL-present, LTL-empty, LTL-degraded, and linked-route behavior.
    - Record every new or changed route in `apiroutes.md`.

33. [ ] Add Command Center audit export.
    - Add a permission-gated export for selected-row audit and activity evidence.
    - Support CSV and PDF-ready output with actor, timestamp, operation, source module, source route, changed fields, reason, correlation id, and redacted values.
    - Prevent export of private notes, margin, cost, credentials, provider payloads, precise coordinates, and restricted audit internals without permission.
    - Add tests for export formatting, permission denial, redaction, empty evidence, and audit of the export action.
    - Record every new or changed route in `apiroutes.md`.

34. [ ] Add Command Center exception ownership handoff.
    - Add a formal handoff flow for moving work between dispatcher, tracking, documents, billing, manager, compliance, and customer operations owners.
    - Require from-owner, to-owner, reason, due time, current blocker state, and next action.
    - Preserve handoff history in the inspector and prevent duplicate unresolved handoffs.
    - Add tests for handoff creation, acceptance, rejection, duplicate blocking, permissions, and audit.
    - Record every new or changed route in `apiroutes.md`.

35. [ ] Add Command Center internal comments.
    - Add short internal comments on selected Command Center items, tied to the source record and visible only to permitted internal users.
    - Support create, list, and redact behavior with actor, timestamp, source module, source record, and correlation id.
    - Prevent comments from exposing customer-visible data, credentials, private notes from other modules, or restricted financial data.
    - Add tests for comment creation, permission denial, redaction, ordering, and audit.
    - Record every new or changed route in `apiroutes.md`.

36. [ ] Add Command Center cross-module duplicate suppression.
    - Detect when the same operational issue appears from multiple modules such as Tasks, Tracking, Documents, Loads, EDI, Load Boards, and LTL Orders.
    - Group duplicates into one primary Command Center row with linked secondary records when the duplicate adds no new action.
    - Keep separate rows only when ownership, SLA, blocker, or required action differs.
    - Add tests for duplicate grouping, separate-action preservation, inspector links, filters, and audit traceability.
    - Record every new or changed route in `apiroutes.md`.

37. [ ] Add Command Center severity policy editor.
    - Add an admin-permissioned policy editor for severity rules by customer, module, SLA type, revenue priority, blocker type, source route, and escalation rule.
    - Version severity policy changes and require reason, effective date, owner, and rollback note.
    - Apply policy consistently to queue sorting, metrics, inspector, alerts, and exports.
    - Add tests for policy validation, unauthorized changes, versioning, severity calculation, and audit.
    - Record every new or changed route in `apiroutes.md`.

38. [ ] Add Command Center incident mode.
    - Add incident-aware mode when STLoads, tracking, EDI, documents, database health, auth, or provider integrations are degraded.
    - Prioritize work affected by the incident and show safe degraded-state guidance without blocking unaffected workflows.
    - Link incident state to observability and runbook evidence.
    - Add tests for incident activation, module impact, unaffected workflows, recovery, and audit.
    - Record every new or changed route in `apiroutes.md`.

39. [ ] Add Command Center customer priority override.
    - Add a permission-gated override to elevate or lower customer-priority work for a selected row or customer scope.
    - Require reason, expiration, customer, owner, and audit reference.
    - Prevent unauthorized priority changes and automatically expire temporary overrides.
    - Add tests for permission denial, expiration, filter/sort impact, redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

40. [ ] Add Command Center workload balancing.
    - Show owner workload by open rows, blockers, overdue work, stale work, and assigned severity.
    - Suggest reassignment candidates when an owner is overloaded or unavailable.
    - Permission-gate workload details that expose restricted records or financial priority.
    - Add tests for workload calculation, suggestion rules, permission redaction, reassignment linkage, and audit.
    - Record every new or changed route in `apiroutes.md`.

41. [ ] Add Command Center daily shift closeout.
    - Add an end-of-shift closeout workflow for unresolved blockers, late risks, handoffs, owner gaps, failed handoffs, stale work, and manager signoff.
    - Require closeout notes, next-shift owner, unresolved risk acceptance, and timestamp.
    - Preserve closeout history and link it to the next shift's Command Center view.
    - Add tests for closeout creation, required fields, manager signoff, history visibility, and audit.
    - Record every new or changed route in `apiroutes.md`.

42. [ ] Add Command Center final release acceptance gate.
    - Define a Command Center-specific production-ready gate covering routes, actions, exports, smoke, permissions, performance, accessibility, audit, rollback, no demo data, no raw codes, and no unreachable buttons.
    - Block release when any Command Center route, action, export, smoke, visual, permission, or accessibility check is missing or stale.
    - Store current evidence paths and signoff owner in release documentation.
    - Add tests for release blocker detection, evidence freshness, required route docs, and signoff completeness.
    - Record every new or changed route in `apiroutes.md`.

43. [ ] Add first-class Search providers for remaining Operations domains.
    - Add direct Search providers for Tracking, EDI/Tenders, Document Templates, Shippers, Assets, and LTL Orders instead of relying only on adjacent route-owned records.
    - Keep each provider company-scoped, permission-gated, indexed, and bounded by the existing Search query, filter, sort, and pagination contract.
    - Return stable result types, plain-English match reasons, safe hrefs, and permissioned actions for each new provider.
    - Add tests for provider registration, tenant isolation, permissions, query matching, no cross-company leakage, and degraded provider behavior.
    - Record every new or changed route in `apiroutes.md`.

44. [ ] Add Search result grouping by Operations entity.
    - Group Search results by Loads, Customers, Carriers, Documents, Tasks, Tracking, LTL Orders, EDI/Tenders, Assets, Shippers, Locations, Contacts, Invoices, and Load Boards.
    - Preserve dense table scanning while making entity groups clear and keyboard accessible.
    - Show grouped counts without introducing demo data, placeholder rows, raw route labels, or cartoon tab styling.
    - Add tests for grouped rendering, empty groups, permission-hidden groups, active selection, keyboard navigation, and responsive wrapping.
    - Record every new or changed route in `apiroutes.md`.

45. [ ] Clean the Search inspector.
    - Replace raw API-facing details with plain-English result fields, related records, latest activity, available actions, and why the result matched.
    - Show safe snippets only and redact private notes, margin, cost, credentials, provider payloads, precise coordinates, and restricted audit internals.
    - Provide direct links to the source record and related records without exposing hidden routes as operator-facing copy.
    - Add tests for inspector rendering, redaction, no raw API copy, related-record links, restricted result behavior, and empty selection.
    - Record every new or changed route in `apiroutes.md`.

46. [ ] Add Search quality feedback from result rows.
    - Add operator feedback controls for wrong result, missing result, stale result, duplicate result, and not useful.
    - Persist feedback to the existing Search quality telemetry model with query, scope, result id, result type, reason, actor, company, and correlation id.
    - Prevent feedback from leaking restricted snippets, private notes, credentials, precise coordinates, financial data, or cross-company identifiers.
    - Add tests for feedback creation, validation, permissions, audit, duplicate feedback handling, and Search Quality page visibility.
    - Record every new or changed route in `apiroutes.md`.

47. [ ] Expand Search logistics identifier coverage.
    - Ensure Search handles load number, PRO, BOL, PO, pickup number, delivery number, reference number, tender id, tracking provider id, trailer, VIN, MC, DOT, SCAC, invoice, claim, email, and phone.
    - Normalize common punctuation, casing, spacing, and partial identifier formats without weakening tenant isolation.
    - Prioritize exact identifier matches ahead of fuzzy or broad-text matches.
    - Add tests for each identifier family, exact-match ranking, partial-match safety, broad-query guards, and redaction of restricted external identifiers.
    - Record every new or changed route in `apiroutes.md`.

48. [ ] Add Search relationship expansion.
    - Show related customer, carrier, driver, shipper, consignee, documents, tasks, tenders, tracking updates, invoices, LTL orders, and load board posts for a selected result.
    - Load related records through permissioned, company-scoped endpoints or existing safe Search payload fields.
    - Keep relationship links read-safe and prevent hidden mutation actions from appearing without permission.
    - Add tests for relationship hydration, permission redaction, broken-link handling, selected-result changes, and no cross-company data.
    - Record every new or changed route in `apiroutes.md`.

49. [ ] Polish Search export formatting.
    - Support clean CSV and Excel exports with operator-facing headers, selected-row export, timestamped filenames, active filter metadata, and deterministic column order.
    - Apply the same redaction rules as Search results and inspector output.
    - Audit every export attempt with actor, company, selected ids, scope, filters, row count, result types, format, and correlation id.
    - Add tests for CSV formatting, Excel formatting, selected-row export, empty export, redaction, permission denial, and audit.
    - Record every new or changed route in `apiroutes.md`.

50. [ ] Add Search keyboard workflow.
    - Support focus search, move through results, open inspector, open source record, close panels, clear filters, and trigger export through accessible keyboard shortcuts.
    - Keep shortcuts discoverable in the existing Keys panel without verbose in-app instructions.
    - Preserve focus visibility and avoid keyboard traps across saved views, recent searches, alerts, results, inspector, and export controls.
    - Add tests for keyboard navigation, focus restoration, panel closing, selected-row behavior, and accessibility labels.
    - Record every new or changed route in `apiroutes.md`.

51. [ ] Add shared Search views.
    - Extend saved Search views to support personal, team, and company scope with owner, pinned state, default state, editable permissions, and last-used tracking.
    - Prevent unauthorized edits to shared views and preserve audit history for create, update, apply, default, pin, and delete actions.
    - Ensure shared views cannot expose restricted scopes or hidden filters to users without permission.
    - Add tests for shared view permissions, default view selection, pinning, dirty state, audit, and cross-company isolation.
    - Record every new or changed route in `apiroutes.md`.

52. [ ] Add live Search post-deploy smoke coverage.
    - Add a deployed-app smoke test for Search query, scope tabs, filters, saved views, recent searches, alerts, export, selected result, inspector, and open-result navigation.
    - Run without starting a local server and support `PLAYWRIGHT_BASE_URL` plus `PLAYWRIGHT_SKIP_WEB_SERVER=1`.
    - Fail on blank screen, panics, raw API copy, permission-denied leaks, demo rows, broken buttons, broken export, or unreachable source links.
    - Add smoke evidence to release documentation and tests.
    - Record every new or changed route in `apiroutes.md`.

53. [ ] Add Search health panel.
    - Show Search index freshness, provider health, delayed integrations, degraded STLoads/Search sources, last successful refresh, and current Search service state in plain English.
    - Keep health details permission-gated and avoid exposing credentials, provider payloads, database internals, hostnames, or raw stack traces.
    - Add safe degraded states when one provider fails while local Search remains usable.
    - Add tests for healthy, stale, degraded, failed, permission-denied, and no-database health states.
    - Record every new or changed route in `apiroutes.md`.

54. [ ] Add Search result confidence labels.
    - Label results as Exact match, Strong match, or Related match based on identifier, field, and fuzzy-match evidence.
    - Prioritize exact load numbers, PRO, BOL, PO, tender IDs, invoice numbers, emails, phone numbers, MC, DOT, SCAC, VIN, and trailer identifiers above broad text matches.
    - Show confidence labels in the result row and inspector without exposing raw scoring internals.
    - Add tests for confidence calculation, exact-match priority, fuzzy fallback, restricted field matches, and stable sorting.
    - Record every new or changed route in `apiroutes.md`.

55. [ ] Add Search duplicate result handling.
    - Detect duplicate or near-duplicate records across Loads, Tracking, Documents, Tasks, LTL Orders, EDI/Tenders, Load Boards, Customers, Carriers, and Shippers.
    - Merge duplicates into one primary result when they represent the same operational record and have the same next action.
    - Keep separate results when ownership, due time, blocker state, source system, or required action differs.
    - Add tests for duplicate grouping, separate-action preservation, inspector relationship links, export output, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

56. [ ] Add Search no-results recovery.
    - Replace dead-end empty states with safe next actions to broaden scope, clear filters, include archived records, check related identifiers, or open recent searches.
    - Keep recovery actions permission-aware and avoid suggesting restricted scopes to unauthorized users.
    - Track no-result recovery choices through Search quality telemetry.
    - Add tests for no-results copy, recovery action links, permission-hidden actions, telemetry, and keyboard access.
    - Record every new or changed route in `apiroutes.md`.

57. [ ] Add Search archived and closed record controls.
    - Add a clear active-only versus include archived, closed, canceled, rejected, and completed records control.
    - Apply the control consistently across Search providers, saved views, recent searches, alerts, exports, and result counts.
    - Prevent unauthorized users from discovering restricted historical records through counts, snippets, exports, or alerts.
    - Add tests for active-only defaults, historical inclusion, saved-view persistence, export behavior, alert behavior, and permission redaction.
    - Record every new or changed route in `apiroutes.md`.

58. [ ] Add Search permission-safe hidden result count.
    - When matching records are hidden by permission, show only a safe message such as "Some results are restricted" without exposing count, type, owner, customer, source, or identifiers unless permitted.
    - Audit restricted-result encounters without leaking restricted result details to the browser.
    - Ensure exports, saved views, alerts, and recent searches cannot reveal hidden results through side channels.
    - Add tests for restricted-result messaging, no type/count leakage, export safety, alert safety, recent-search safety, and audit.
    - Record every new or changed route in `apiroutes.md`.

59. [ ] Add Search result freshness indicators.
    - Show whether each result comes from live data, cached data, delayed data, or a degraded provider.
    - Display last-updated time in operator-friendly wording and keep timestamps timezone-safe.
    - Carry freshness through inspector details, exports, saved views, recent searches, and alerts where relevant.
    - Add tests for live, cached, stale, degraded, missing timestamp, timezone, and export freshness behavior.
    - Record every new or changed route in `apiroutes.md`.

60. [ ] Add saved Search view governance.
    - Add owner, shared scope, last modified by, last modified at, default source, reset-to-default, and change reason for saved Search views.
    - Audit view governance actions and block unauthorized shared-view changes.
    - Prevent shared views from persisting filters or scopes that the current user cannot access.
    - Add tests for owner changes, reset-to-default, modified metadata, change reasons, permission denial, and cross-company isolation.
    - Record every new or changed route in `apiroutes.md`.

61. [ ] Add Search export review step.
    - Before exporting, show row count, selected row count, included scopes, date filters, archived-record inclusion, redaction status, file format, and permission restrictions.
    - Require confirmation for broad exports, restricted scopes, or high row counts.
    - Audit confirmed, canceled, denied, and failed export attempts.
    - Add tests for review content, confirmation, cancellation, permission denial, broad export blocking, redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

62. [ ] Add final Search production acceptance gate.
    - Add a production acceptance check that verifies Search routes, scope controls, filters, inspector, saved views, recent searches, alerts, exports, provider health, permissions, redaction, keyboard access, and live post-deploy smoke.
    - Block release if Search has blank screens, panics, unreachable buttons, raw API copy, broken exports, stale route docs, demo data, cross-company leakage, or missing provider coverage.
    - Store evidence paths, last verified date, responsible owner, and unresolved risk notes in release documentation.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

63. [ ] Add Dashboard role-based modes.
    - Add dispatcher, tracking, billing, documents, manager, and executive Dashboard modes with permission-aware default sections, sorting, columns, filters, and saved layout behavior.
    - Keep each mode backed by real company-scoped data and prevent hidden permissions from exposing restricted fields, counts, actions, or exports.
    - Persist each user's selected mode without breaking existing dashboard preferences and layouts.
    - Add tests for mode defaults, permission gating, preference persistence, restricted mode denial, and layout compatibility.
    - Record every new or changed route in `apiroutes.md`.

64. [ ] Add Dashboard exception command strip.
    - Add a compact top command strip for overdue, unassigned, blocked, stale, failed integrations, billing-ready, document-missing, pickup-risk, and delivery-risk work.
    - Make every command strip item clickable and filter the Dashboard to the matching route-backed records.
    - Show zero, degraded, loading, and permission-hidden states without demo rows or raw route copy.
    - Add tests for filter activation, counts, empty states, degraded states, permissions, and no layout overlap.
    - Record every new or changed route in `apiroutes.md`.

65. [ ] Add Dashboard owner workload view.
    - Show owner workload by open work, overdue work, blockers, stale records, high-severity rows, reassignment candidates, and unassigned work.
    - Support drill-in from owner workload to the filtered Dashboard rows the owner is responsible for.
    - Redact restricted records and financial priority from users without permission.
    - Add tests for workload calculations, owner filters, unassigned handling, permission redaction, and stale-work behavior.
    - Record every new or changed route in `apiroutes.md`.

66. [ ] Add Dashboard SLA clock clarity.
    - Add plain-English SLA timers for pickup risk, delivery risk, tender deadline, document deadline, billing packet deadline, carrier response deadline, and customer response deadline.
    - Keep SLA calculations timezone-safe and customer-policy aware.
    - Surface SLA state consistently in summary, rows, inspector, filters, exports, and alerts.
    - Add tests for SLA calculation, timezone boundaries, overdue state, due-soon state, customer-specific policy, and export output.
    - Record every new or changed route in `apiroutes.md`.

67. [ ] Add Dashboard next-action column.
    - Add a route-backed next-action column with actions such as call carrier, assign owner, request POD, fix EDI, push load board, review billing, update tracking, and resolve document issue.
    - Derive next action from source data rather than static labels.
    - Keep actions permission-aware and prevent hidden mutation buttons from rendering for unauthorized users.
    - Add tests for next-action derivation, row rendering, inspector consistency, action permission gating, and empty next-action fallback.
    - Record every new or changed route in `apiroutes.md`.

68. [ ] Add Dashboard cross-module drill-in.
    - Expand the inspector to show linked load, tracking, documents, tender, LTL order, invoice, tasks, customer, carrier, load board post, and audit trail for the selected record.
    - Hydrate linked records through company-scoped, permissioned route calls or safe embedded response fields.
    - Keep broken links, restricted links, and degraded linked modules safe and clear.
    - Add tests for linked-record hydration, permission redaction, broken link handling, selected-row changes, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

69. [ ] Add Dashboard manager escalation workflow.
    - Add a permission-gated escalation action with reason, target manager, severity, due time, source record, current owner, and audit reference.
    - Prevent duplicate unresolved escalations for the same record and escalation type.
    - Show escalation state in row, inspector, owner workload, exports, and activity.
    - Add tests for escalation creation, duplicate blocking, permission denial, audit, activity feed, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

70. [ ] Add Dashboard shift handoff.
    - Add an end-of-shift handoff workflow for unresolved blockers, late risks, stale work, owner changes, open exceptions, failed integrations, and next-shift notes.
    - Require next-shift owner, unresolved risk acceptance, manager signoff when needed, and timestamp.
    - Preserve handoff history and make it visible to the next shift through Dashboard mode and inspector.
    - Add tests for handoff creation, required fields, manager signoff, next-shift visibility, history retention, and audit.
    - Record every new or changed route in `apiroutes.md`.

71. [ ] Add Dashboard alert rules.
    - Add saved Dashboard alert rules for unassigned count, late risk, document missing, EDI failed, tracking stale, billing ready, failed load board push, and owner overload.
    - Support rule owner, scope, threshold, schedule, notification target, last run, next run, and permission-aware results.
    - Prevent alerts from revealing restricted records or counts to unauthorized users.
    - Add tests for rule creation, evaluation, permission redaction, threshold behavior, failure handling, and audit.
    - Record every new or changed route in `apiroutes.md`.

72. [ ] Add Dashboard near-term forecasting.
    - Add forecast panels for the next 2, 4, 8, and 24 hours covering pickups, deliveries, billing packets, tenders, document deadlines, tracking check-ins, and customer escalations.
    - Use route-backed company data and existing SLA policy rather than placeholder projections.
    - Show forecast risk in summary, filters, inspector, and exports.
    - Add tests for forecast windows, timezone behavior, empty forecasts, permission redaction, export output, and stale-source behavior.
    - Record every new or changed route in `apiroutes.md`.

73. [ ] Add Dashboard per-panel data freshness.
    - Show live, stale, cached, degraded, failed, or permission-hidden freshness state for summary, load console, exceptions, my work, health, activity, and any role-mode panels.
    - Keep freshness state visible without crowding the Dashboard or exposing provider internals.
    - Carry freshness into exports and inspector details where relevant.
    - Add tests for panel freshness states, stale thresholds, degraded providers, refresh behavior, and export metadata.
    - Record every new or changed route in `apiroutes.md`.

74. [ ] Add Dashboard export review.
    - Before export, show section, row count, selected row count, filters, role mode, redaction state, freshness state, format, and permission restrictions.
    - Require confirmation for broad exports, restricted exports, stale data exports, or high row counts.
    - Audit confirmed, canceled, denied, and failed export attempts.
    - Add tests for review content, confirmation, cancellation, permission denial, redaction, stale-data warning, and audit.
    - Record every new or changed route in `apiroutes.md`.

75. [ ] Add Dashboard bulk action safety preview.
    - Before applying bulk actions, show affected, skipped, blocked, stale, permission-denied, already-complete, and error-prone records.
    - Require explicit confirmation for risky bulk actions such as status change, reassignment, load board push, escalation, or archive.
    - Write audit evidence for preview, confirmation, completion, partial success, and failure.
    - Add tests for preview calculations, confirmation, blocked rows, permission denial, partial success, idempotency, and audit.
    - Record every new or changed route in `apiroutes.md`.

76. [ ] Add Dashboard deployed post-release smoke.
    - Add a deployed-app smoke test for login, Dashboard load, refresh, filters, inspector, role modes, command strip, actions, bulk preview, exports, layouts, preferences, alerts, and no blank screen.
    - Run without starting a local server and support `PLAYWRIGHT_BASE_URL` plus `PLAYWRIGHT_SKIP_WEB_SERVER=1`.
    - Fail on panics, disposed signals, unreachable buttons, raw API copy, demo rows, broken exports, missing route docs, layout overlap, or permission leaks.
    - Store smoke evidence and release blocker output in Dashboard release documentation.
    - Record every new or changed route in `apiroutes.md`.

77. [ ] Clean Dashboard visual contract.
    - Tighten Dashboard KPI strips, panel borders, table widths, scroll behavior, inspector alignment, empty states, action placement, and responsive wrapping.
    - Keep the existing Saber visual contract while removing overlap, weak outlines, cramped text, raw route labels, and inconsistent button styling.
    - Verify desktop, laptop, tablet, and narrow viewport layouts without serving the app locally.
    - Add tests for visual regression, no overlap, no layout shift, focus states, contrast, responsive tables, and clean empty states.
    - Record every new or changed route in `apiroutes.md`.

78. [ ] Add Dashboard route failure map.
    - Show a permission-aware route health matrix for summary, loads, tasks, exceptions, health, activity, preferences, layouts, refresh, record inspector, actions, bulk, stream, and export.
    - Display plain-English route state without exposing database internals, stack traces, credentials, hostnames, or raw provider payloads.
    - Link failed route families to safe retry, degraded-state guidance, and release evidence when permitted.
    - Add tests for healthy routes, failed routes, partial failures, permission redaction, retry behavior, and no raw technical leakage.
    - Record every new or changed route in `apiroutes.md`.

79. [ ] Add Dashboard action outcome history.
    - Store and display the latest action outcome for assign, status change, push load board, create task, escalation, export, and bulk actions.
    - Show actor, timestamp, result, affected count, skipped count, failed count, reason, and correlation id in row and inspector views where permitted.
    - Prevent restricted action details from leaking through row copy, exports, or activity feeds.
    - Add tests for successful action history, failed action history, partial bulk history, permission redaction, and audit linkage.
    - Record every new or changed route in `apiroutes.md`.

80. [ ] Add Dashboard pinned critical work.
    - Allow managers to pin critical Dashboard rows so they remain visible across filters, role modes, refreshes, and shift handoffs.
    - Require pin reason, owner, optional expiration, source record, and audit reference.
    - Prevent unauthorized pinning and automatically remove expired pins.
    - Add tests for pin creation, expiration, filter visibility, permission denial, handoff persistence, and audit.
    - Record every new or changed route in `apiroutes.md`.

81. [ ] Add Dashboard in-results search.
    - Add a local Dashboard table search for load, customer, carrier, owner, reference, city, exception, task title, document state, tracking state, and LTL order identifiers.
    - Keep the local search scoped to already-permitted Dashboard rows and avoid issuing broad hidden searches.
    - Preserve active filters, role mode, selected row, pagination, and export behavior.
    - Add tests for local filtering, selected-row retention, empty local results, permission safety, pagination reset, and keyboard access.
    - Record every new or changed route in `apiroutes.md`.

82. [ ] Add Dashboard row aging.
    - Show how long each row has been open, unassigned, blocked, stale, overdue, or waiting on an external party.
    - Use timezone-safe calculations and preserve aging metadata through summary, rows, inspector, filters, exports, and alerts.
    - Highlight aging thresholds without overpowering the existing visual contract.
    - Add tests for aging calculations, threshold labels, timezone boundaries, stale states, export output, and sorting.
    - Record every new or changed route in `apiroutes.md`.

83. [ ] Add Dashboard customer priority policy.
    - Apply customer priority tiers and customer-specific SLA rules to Dashboard sorting, severity, command strip counts, alerts, and escalation behavior.
    - Show customer priority plainly in the row and inspector when permitted.
    - Prevent unauthorized users from seeing restricted revenue, margin, contract, or priority rationale details.
    - Add tests for priority calculation, customer policy overrides, sorting impact, permission redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

84. [ ] Add Dashboard exception root cause.
    - Classify blocker root cause as carrier, customer, facility, document, EDI, tracking, billing, internal owner, integration, compliance, or unknown.
    - Show root cause in rows, filters, inspector, exports, alerts, and manager escalation workflows.
    - Require root cause updates to be permissioned and audited when manually corrected.
    - Add tests for automatic root cause mapping, manual correction, permission denial, export output, alerts, and audit.
    - Record every new or changed route in `apiroutes.md`.

85. [ ] Add Dashboard manager notes.
    - Add permissioned manager notes tied to Dashboard rows for escalation and handoff context.
    - Keep notes internal-only and prevent exposure to customer-visible, carrier-visible, export, or public portal surfaces unless explicitly permitted.
    - Support create, edit, redact, list, and audit history for manager notes.
    - Add tests for note creation, edit, redaction, permission denial, export redaction, ordering, and audit.
    - Record every new or changed route in `apiroutes.md`.

86. [ ] Add Dashboard today and tomorrow operating view.
    - Add a planning lens for today's pickups, today's deliveries, tomorrow's risk, overnight handoff, pending tenders, document deadlines, billing readiness, and tracking check-ins.
    - Use real company-scoped data and timezone-safe date windows.
    - Keep the view compatible with role modes, filters, inspector, exports, and saved layouts.
    - Add tests for today window, tomorrow window, overnight handoff, timezone behavior, empty states, permissions, and export output.
    - Record every new or changed route in `apiroutes.md`.

87. [ ] Add Dashboard tablet operator verification.
    - Verify Dashboard remains usable on tablet-width viewports with no hidden critical actions, unreadable tables, clipped buttons, overlapping text, or broken inspector behavior.
    - Preserve dense desktop behavior while using safe responsive wrapping and scroll containers on tablet.
    - Include command strip, filters, tables, inspector, bulk preview, export review, and role-mode controls in the tablet check.
    - Add tests for tablet viewport layout, touch-target size, focus states, horizontal scroll, inspector behavior, and no layout shift.
    - Record every new or changed route in `apiroutes.md`.

88. [ ] Add Dashboard data reconciliation warnings.
    - Compare Dashboard counts against source tabs and route-owned counts for loads, tasks, documents, tracking, EDI/Tenders, load boards, LTL orders, and activity.
    - Show a safe warning when Dashboard counts disagree with source systems beyond an allowed tolerance.
    - Log reconciliation mismatches with route family, company, source count, dashboard count, tolerance, and correlation id.
    - Add tests for matching counts, mismatched counts, degraded sources, permission redaction, warning display, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

89. [ ] Add Dashboard undo and correction path.
    - Add safe correction paths for reversible Dashboard actions such as owner assignment, status updates, pins, escalation notes, manager notes, and selected bulk changes.
    - Require reason and audit evidence for corrections instead of silently reverting state.
    - Prevent undo for irreversible or externally published actions such as already-pushed load board actions unless a safe compensating action exists.
    - Add tests for reversible correction, irreversible action blocking, permission denial, audit, idempotency, and operator-facing outcome messages.
    - Record every new or changed route in `apiroutes.md`.

90. [ ] Add Operations tri-surface button and route inventory.
    - Inventory every visible button, link, tab, filter, export control, saved-view control, alert control, inspector action, bulk action, and refresh action in Command Center, Search, and Dashboard.
    - Map each control to an implemented route, safe browser navigation target, local-only action, or explicit permission-disabled state.
    - Remove or disable any control that has no implemented route, no safe navigation target, no local behavior, or no valid permission state.
    - Add tests that click or validate every visible control on `/operations`, `/search`, and `/dashboard` without serving the app locally.
    - Record every new or changed route in `apiroutes.md`.

91. [ ] Add Operations tri-surface navigation and raw-link cleanup.
    - Verify Command Center, Search, and Dashboard navigation targets all route to real browser pages or safe download flows.
    - Replace visible API-style anchors with buttons or operator-facing labels when the target is an API action, export endpoint, mutation endpoint, or internal route.
    - Prevent raw `/api/...` strings, route names, mutation URLs, internal enum values, SQL labels, provider payload labels, and debug copy from appearing in cards, tables, inspectors, empty states, exports, or action bars.
    - Add tests for raw-link absence, working browser navigation, API-action button behavior, disabled permission states, and clean operator copy.
    - Record every new or changed route in `apiroutes.md`.

92. [ ] Add Operations tri-surface API failure matrix.
    - Build a failure matrix for every Command Center, Search, and Dashboard API route covering success, loading, empty, degraded, unauthorized, forbidden, rate-limited, validation failure, server failure, and unavailable states.
    - Ensure permitted users do not see unexpected 401, 403, or 500 failures during normal tab load, refresh, export, inspector, saved-view, alert, or action workflows.
    - Show plain-English recovery options for failed routes without leaking stack traces, database errors, provider payloads, credentials, tokens, cookies, authorization headers, or raw correlation internals.
    - Add tests for route-level failure rendering, retry behavior, degraded partial data, permission denial, and no blank screen across `/operations`, `/search`, and `/dashboard`.
    - Record every new or changed route in `apiroutes.md`.

93. [ ] Add Operations tri-surface route documentation drift gate.
    - Compare implemented backend routes, frontend route calls, export/download routes, mutation routes, and smoke-covered mocked routes for Command Center, Search, and Dashboard against `apiroutes.md`.
    - Fail the gate when any implemented route is undocumented, any documented route is stale, any frontend call is missing from smoke coverage, or any route has mismatched method, path, permission, idempotency, CSRF, redaction, or audit requirements.
    - Include route evidence for `/operations`, `/search`, `/dashboard`, their API route families, export flows, saved views, alerts, preferences, layouts, bulk actions, inspector hydration, and post-deploy smoke.
    - Add tests or scripts for drift detection and release-blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

94. [ ] Add Loads end-to-end lifecycle clarity.
    - Show one route-backed load lifecycle from quote, tender, or intake through created, covered, dispatched, in transit, delivered, billed, and closed.
    - Display current phase, next safe action, blockers, owner, SLA state, and source of truth on every load row and inspector.
    - Prevent impossible lifecycle transitions and require reason, idempotency key, CSRF, company scope, and audit evidence for lifecycle mutations.
    - Add tests for lifecycle phase mapping, valid transitions, invalid transition rejection, permission denial, next-action display, and audit.
    - Record every new or changed route in `apiroutes.md`.

95. [ ] Add production Loads detail route.
    - Build `/loads/:id` as a full production detail page with overview, stops, carrier, tracking, documents, financials, exceptions, audit, messages, and activity sections.
    - Hydrate every section from implemented company-scoped routes or safe embedded load payload fields.
    - Show clean loading, empty, degraded, forbidden, not found, and stale-selection states without demo rows or raw API copy.
    - Add tests for detail route load, section hydration, direct URL navigation, permission redaction, missing load, and broken linked-section behavior.
    - Record every new or changed route in `apiroutes.md`.

96. [ ] Add Loads stop management.
    - Add multi-stop stop CRUD with stop type, sequence, appointment windows, facility rules, address, contact, arrival status, departure status, timezone, notes, and stop-level documents.
    - Enforce sequence validation, timezone-safe appointment rules, duplicate stop prevention, and company scope.
    - Show stop status in Loads rows, inspector, detail page, tracking readiness, documents, and exports.
    - Add tests for stop create, update, reorder, delete or archive, appointment validation, document linkage, permissions, and audit.
    - Record every new or changed route in `apiroutes.md`.

97. [ ] Add Loads carrier assignment workflow.
    - Add assign, unassign, reassign, compliance check, carrier contact, dispatch contact, eligibility blockers, override with reason, and carrier assignment audit.
    - Prevent assignment when carrier authority, insurance, safety, equipment, lane, customer rule, or compliance state blocks dispatch unless an authorized override is recorded.
    - Surface assignment state in rows, inspector, detail page, Command Center, Dashboard, Search, exports, and tasks.
    - Add tests for assignment, reassignment, compliance blockers, override permission, cross-company carrier rejection, and audit.
    - Record every new or changed route in `apiroutes.md`.

98. [ ] Add Loads rate confirmation workflow.
    - Generate, preview, send, resend, revise, void, accept, reject, and store signed rate confirmations from load, carrier, lane, equipment, financial, accessorial, and terms data.
    - Preserve version history and route every carrier response to activity, documents, audit, and exceptions when needed.
    - Redact margin, internal notes, private contacts, and restricted financial fields from users without permission.
    - Add tests for generation, preview, send, resend, versioning, carrier acceptance, rejection, redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

99. [ ] Add Loads accessorial workflow.
    - Add detention, layover, truck ordered not used, lumper, driver assist, extra stop, redelivery, storage, facility delay, and other accessorial evidence workflows.
    - Capture reason code, stop, timeline evidence, documents, amount, approval state, billing handoff, customer visibility, carrier visibility, and audit references.
    - Prevent unauthorized financial edits and route approved accessorials to billing readiness.
    - Add tests for accessorial creation, evidence package, approval, rejection, billing handoff, permission redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

100. [ ] Add Loads exception workflow.
    - Add load-level exceptions with severity, owner, root cause, blocking state, next action, SLA, escalation, resolution, and audit evidence.
    - Support exception types for carrier, customer, facility, documents, tracking, EDI, billing, STLoads, compliance, and internal owner issues.
    - Surface exceptions in Loads rows, inspector, detail, Command Center, Dashboard, Search, tasks, and exports.
    - Add tests for exception create, update, escalate, resolve, duplicate prevention, permission denial, and audit.
    - Record every new or changed route in `apiroutes.md`.

101. [ ] Add Loads appointment management.
    - Add pickup and delivery appointment scheduling, confirmation, missed appointment, reschedule history, facility constraints, appointment source, and customer notification impact.
    - Keep appointment calculations timezone-safe and facility-rule aware.
    - Link appointment state to SLA risk, tracking ETA, stop status, exceptions, and customer updates.
    - Add tests for scheduling, confirmation, missed appointment, reschedule, facility restriction, timezone handling, and audit.
    - Record every new or changed route in `apiroutes.md`.

102. [ ] Add Loads document generation from load data.
    - Generate required documents from the load form and load detail data, including BOL, rate confirmation, delivery documents, invoice packet, POD checklist, and customer-required documents.
    - Store generated documents on the load with version, template, actor, timestamp, source data snapshot, export/download route, and audit evidence.
    - Keep document generation separate from upload-only flows and prevent generated documents from exposing restricted internal fields.
    - Add tests for document generation, versioning, download/export, required document readiness, redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

103. [ ] Add Loads bulk operations.
    - Add bulk assign owner, update status, export, archive, push to STLoads, request tracking, create tasks, document reminders, and exception creation.
    - Preview affected, skipped, blocked, stale, already-complete, permission-denied, and failed rows before mutation.
    - Require confirmation, CSRF, idempotency, company scope, and audit evidence for bulk mutations.
    - Add tests for bulk preview, confirmation, partial success, blocked rows, permission denial, idempotency replay, and audit.
    - Record every new or changed route in `apiroutes.md`.

104. [ ] Add Loads conflict handling.
    - Add stale edit protection, duplicate load detection, duplicate reference detection, duplicate tender detection, overlapping carrier assignment warnings, and concurrent update handling.
    - Show plain-English conflict recovery without losing entered data or exposing another company's record details.
    - Preserve conflict evidence in audit and activity when a user resolves or overrides a conflict.
    - Add tests for duplicate detection, stale update rejection, draft preservation, override permission, cross-company redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

105. [ ] Add Loads customer and carrier visibility rules.
    - Define and enforce what customer-facing and carrier-facing users may see for load status, stops, appointments, documents, tracking, accessorials, contacts, and messages.
    - Prevent exposure of margin, internal notes, private audit fields, restricted contacts, provider payloads, precise coordinates, and sensitive documents.
    - Apply visibility rules consistently to API responses, browser pages, exports, generated documents, notifications, and portals.
    - Add tests for allowlists, denylists, role-specific responses, export redaction, generated document redaction, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

106. [ ] Add Loads financial readiness.
    - Show billing-ready, missing POD, missing rate confirmation, accessorial pending, invoice hold, margin posted or restricted, customer billing state, carrier pay state, and accounting handoff state.
    - Permission-gate rates, costs, margin, invoice values, payables, and accounting notes.
    - Route billing-ready and invoice-hold states into Dashboard, Command Center, Tasks, Search, and exports.
    - Add tests for financial readiness calculation, permission redaction, billing handoff, invoice hold, export output, and audit.
    - Record every new or changed route in `apiroutes.md`.

107. [ ] Add Loads tracking readiness.
    - Show tracking method, check-call cadence, provider health, stale update state, ETA risk, appointment risk, customer update readiness, and tracking exception state.
    - Link tracking readiness to the Tracking tab route family and prevent browser-fabricated tracking states.
    - Surface tracking readiness in rows, inspector, detail page, Dashboard, Command Center, Search, and exports.
    - Add tests for readiness calculation, provider degradation, stale update, ETA risk, permission redaction, and linked tracking route behavior.
    - Record every new or changed route in `apiroutes.md`.

108. [ ] Add Loads STLoads handoff readiness.
    - Show plain-English STLoads readiness before posting, including missing carrier, bad equipment, blocked customer, incomplete lane, expired appointment, restricted lane, document blockers, and compliance blockers.
    - Prevent STLoads publish, withdraw, close, retry, or requeue actions when readiness or lifecycle state makes the action unsafe.
    - Link STLoads readiness to Load Boards, Command Center, Dashboard, Search, and Tasks.
    - Add tests for readiness blockers, eligible states, permission denial, disabled actions, successful queueing, and audit.
    - Record every new or changed route in `apiroutes.md`.

109. [ ] Add Loads audit timeline.
    - Add one chronological load activity feed covering create, edit, tender, carrier assignment, status change, stop update, appointment change, document generation, tracking update, accessorial, billing handoff, export, and closeout.
    - Redact restricted values and preserve actor, route, timestamp, reason, correlation id, source system, and previous/new value where permitted.
    - Show the timeline in inspector, detail page, exports, and support evidence views.
    - Add tests for activity ordering, redaction, route attribution, mutation audit linkage, export evidence, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

110. [ ] Polish Loads search and filters.
    - Add fast filters for customer, carrier, lane, status, owner, pickup date, delivery date, tracking risk, documents missing, billing hold, STLoads state, exception state, and archive state.
    - Preserve filters in URL state, preferences, saved views, exports, pagination, inspector selection, and post-refresh state.
    - Keep filters permission-aware and prevent restricted values from appearing in choices or counts.
    - Add tests for each filter, URL state, saved view behavior, export filters, pagination reset, permission redaction, and no-results states.
    - Record every new or changed route in `apiroutes.md`.

111. [ ] Add Loads export review.
    - Before export, show row count, selected ids, active filters, included columns, redaction state, financial visibility, archive inclusion, file format, and freshness state.
    - Require confirmation for broad exports, restricted financial fields, archive-inclusive exports, stale data exports, or high row counts.
    - Audit confirmed, canceled, denied, and failed exports.
    - Add tests for export review, confirmation, cancellation, redaction, permission denial, stale warning, and audit.
    - Record every new or changed route in `apiroutes.md`.

112. [ ] Add Loads route failure matrix.
    - Build a Loads route failure matrix covering list, detail, create, update, preferences, requirements, templates, tenders, stops, documents, carrier assignment, tracking, accounting, STLoads, bulk, and export routes.
    - Cover success, loading, empty, no-results, degraded, unauthorized, forbidden, validation failure, rate-limited, conflict, server failure, and unavailable states.
    - Show plain-English recovery actions without leaking SQL errors, stack traces, provider payloads, credentials, tokens, cookies, authorization headers, or raw correlation internals.
    - Add tests for route-level failure rendering, retry behavior, degraded partial data, permission denial, conflict handling, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

113. [ ] Clean Loads visual contract.
    - Tighten Loads table density, panel borders, command controls, inspector layout, detail page sections, status chips, empty states, export review, bulk preview, and responsive wrapping.
    - Keep the existing Saber visual contract while removing weak outlines, clipped columns, raw route labels, inconsistent buttons, overlapping text, and cramped action bars.
    - Verify desktop, laptop, tablet, and narrow viewport layouts without serving the app locally.
    - Add tests for visual regression, no overlap, no layout shift, contrast, focus states, responsive tables, and clean empty states.
    - Record every new or changed route in `apiroutes.md`.

114. [ ] Add Loads template governance.
    - Add template owner, version, approval state, customer scope, equipment scope, disabled state, default state, change reason, and audit evidence for load templates.
    - Prevent use of disabled, unapproved, customer-incompatible, or permission-restricted templates.
    - Preserve template version evidence on loads created from templates.
    - Add tests for template approval, disabled template blocking, customer-specific template selection, version preservation, permission denial, and audit.
    - Record every new or changed route in `apiroutes.md`.

115. [ ] Add Loads draft recovery.
    - Autosave new-load and edit-load drafts with user, company, route, form section, timestamp, source mode, and source record reference.
    - Recover drafts after refresh, sign-out, session restore, or navigation away while preventing stale draft submission over newer load data.
    - Support safe discard with confirmation and audit evidence.
    - Add tests for autosave, recovery, discard, stale draft rejection, permission safety, and no cross-company draft exposure.
    - Record every new or changed route in `apiroutes.md`.

116. [ ] Add Loads amendment workflow.
    - Add formal amendments after dispatch for changed stops, rates, appointments, equipment, carrier, customer requirements, documents, and accessorial terms.
    - Require amendment reason, affected fields, previous values, proposed values, approval state when needed, customer/carrier notification state, and audit evidence.
    - Prevent silent overwrite of dispatched or financially relevant load data.
    - Add tests for amendment creation, approval, rejection, notification impact, restricted financial changes, and audit.
    - Record every new or changed route in `apiroutes.md`.

117. [ ] Add Loads cancellation workflow.
    - Add cancellation before and after dispatch with reason, cancellation phase, customer notification, carrier notification, document impact, billing impact, task impact, and STLoads withdrawal impact.
    - Prevent cancellation when legal hold, billing lock, claim state, or carrier settlement state blocks cancellation unless an authorized compensating workflow exists.
    - Show cancellation state in Loads, Dashboard, Command Center, Search, Load Boards, Documents, Tracking, and Tasks.
    - Add tests for pre-dispatch cancellation, post-dispatch cancellation, blocked cancellation, notification records, STLoads withdrawal linkage, and audit.
    - Record every new or changed route in `apiroutes.md`.

118. [ ] Add Loads closeout checklist.
    - Add a closeout checklist covering delivery confirmed, POD received, accessorials resolved, documents complete, tracking closed, exceptions resolved, billing ready, audit complete, and customer requirements satisfied.
    - Prevent final closeout until required checklist items are complete or an authorized override reason is recorded.
    - Surface closeout state in Loads rows, inspector, detail page, Dashboard, Command Center, Search, and exports.
    - Add tests for checklist completion, blocker display, override permission, closeout transition, export output, and audit.
    - Record every new or changed route in `apiroutes.md`.

119. [ ] Add Loads reference number governance.
    - Add governance for PO, BOL, PRO, pickup, delivery, customer, tender, carrier, invoice, and external reference numbers.
    - Enforce customer-required references, uniqueness rules, duplicate warnings, format rules, source lineage, and edit history.
    - Prevent reference updates from hiding duplicates or exposing cross-company record details.
    - Add tests for required references, duplicate detection, format validation, edit history, customer rules, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

120. [ ] Add Loads commodity and equipment validation.
    - Validate hazmat, reefer temperature, high value, pallet count, weight, dimensions, seal requirements, food-grade requirements, team requirements, liftgate, driver assist, and special handling.
    - Link commodity and equipment requirements to carrier eligibility, customer rules, facility rules, documents, STLoads readiness, and tracking readiness.
    - Prevent dispatch, publish, or carrier assignment when requirements are incomplete or incompatible.
    - Add tests for requirement validation, carrier compatibility, customer rules, facility rules, document requirements, and blocker display.
    - Record every new or changed route in `apiroutes.md`.

121. [ ] Add Loads customer-specific rules.
    - Add customer rules for required fields, references, documents, carriers, appointment windows, visibility, billing, tender acceptance, equipment, commodity handling, and communication policy.
    - Apply rules during new load, load edit, tender acceptance, template creation, dispatch, closeout, export, and customer notifications.
    - Show rule blockers in plain English and prevent unauthorized rule bypass.
    - Add tests for customer rule enforcement, override permission, tender intake, template use, export redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

122. [ ] Add Loads facility rule enforcement.
    - Add pickup and delivery facility rules for appointment requirement, dock hours, access notes, equipment restrictions, driver instructions, detention policy, lumper policy, check-in process, and geofence expectations.
    - Apply facility rules to stop validation, appointment scheduling, dispatch readiness, tracking readiness, accessorial eligibility, and customer notifications.
    - Keep facility instructions permission-aware and customer/carrier safe.
    - Add tests for appointment rule enforcement, dock-hour validation, equipment restriction blockers, detention rule linkage, and visibility redaction.
    - Record every new or changed route in `apiroutes.md`.

123. [ ] Add Loads messaging.
    - Add load-level internal notes, customer-safe messages, carrier-safe messages, pinned messages, mentions, attachments, and message audit history.
    - Separate internal, customer-visible, carrier-visible, billing-visible, and support-visible message scopes.
    - Prevent private notes, restricted attachments, credentials, financial details, and audit internals from leaking to unauthorized users.
    - Add tests for message creation, scope visibility, mention behavior, attachment linkage, export redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

124. [ ] Add Loads notification center.
    - Add notification rules for customer, carrier, dispatcher, tracking, billing, documents, manager, and support recipients by load event, exception, SLA, document, billing, tracking, STLoads, and closeout state.
    - Track notification queued, sent, failed, suppressed, retried, and acknowledged states.
    - Prevent notifications from exposing restricted fields or sending from stale load data.
    - Add tests for notification rule evaluation, recipient selection, failed notification handling, retry, suppression, redaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

125. [ ] Add Loads claims and OS&D workflow.
    - Add shortage, overage, damage, loss, claim state, photos, documents, responsible party, reserve amount, customer visibility, carrier visibility, billing hold, and settlement linkage.
    - Link OS&D and claims to load exceptions, documents, financial readiness, closeout, audit, and retention.
    - Permission-gate reserve amounts, internal claim notes, sensitive documents, and settlement data.
    - Add tests for claim creation, OS&D evidence, billing hold, document linkage, permission redaction, closeout blocker, and audit.
    - Record every new or changed route in `apiroutes.md`.

126. [ ] Add Loads retention and legal hold.
    - Add load-level retention and legal hold behavior for claims, audit retention, invoice retention, customer contract retention, document retention, and litigation hold.
    - Block destructive actions, purge, archive cleanup, document deletion, evidence stripping, and unsafe corrections when hold or retention policy applies.
    - Show hold state only to permitted users and keep ordinary operators on safe workflow guidance.
    - Add tests for legal hold creation, retention blocker behavior, destructive action denial, permission redaction, archive interaction, and audit.
    - Record every new or changed route in `apiroutes.md`.

127. [ ] Add Loads performance analytics.
    - Add analytics for cycle time, tender-to-cover, pickup on-time, delivery on-time, dwell, detention, carrier responsiveness, document completion, billing lag, exception frequency, and closeout quality.
    - Support filters by customer, carrier, lane, facility, owner, equipment, commodity, date range, and load status where permitted.
    - Aggregate without exposing restricted personal, financial, customer, carrier, or cross-company data.
    - Add tests for analytics calculation, filters, permission redaction, tenant isolation, empty analytics, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

128. [ ] Add Loads import quality controls.
    - Add CSV, API, template, and tender import validation with row-level errors, duplicate detection, rollback, source lineage, idempotency, and partial-create prevention.
    - Preserve rejected import evidence without creating unsafe loads.
    - Show operator-facing validation messages and downloadable error reports without raw payload leakage.
    - Add tests for valid import, invalid import, duplicate import, rollback, row errors, permission denial, and audit.
    - Record every new or changed route in `apiroutes.md`.

129. [ ] Add Loads customer portal contract.
    - Define exactly which load fields future customer portal users may see for status, stops, appointments, documents, tracking, exceptions, accessorials, messages, and closeout.
    - Define fields that must never be exposed, including margin, internal notes, private contacts, restricted audit, provider payloads, precise coordinates, sensitive documents, and override details.
    - Align APIs, exports, notifications, generated documents, and future portal responses to the same allowlist and denylist.
    - Add tests for customer visibility allowlists, denylists, export redaction, notification redaction, and cross-company isolation.
    - Record every new or changed route in `apiroutes.md`.

130. [ ] Add Loads tablet dispatcher verification.
    - Verify dispatcher workflows remain usable on tablet widths, including filters, row actions, inspector, new load, bulk preview, export review, and detail route sections.
    - Preserve dense desktop behavior while using safe responsive wrapping and scroll containers on tablet.
    - Prevent hidden critical actions, clipped controls, overlapping text, unreadable tables, and broken inspector behavior.
    - Add tests for tablet viewport layout, touch target size, focus states, horizontal scroll, inspector behavior, and no layout shift.
    - Record every new or changed route in `apiroutes.md`.

131. [ ] Add final Loads production acceptance gate.
    - Add a Loads-specific release gate covering routes, actions, lifecycle, detail route, new load, exports, generated documents, permissions, redaction, bulk preview, STLoads readiness, no demo data, no raw API text, no blank screen, and post-deploy smoke.
    - Block release when route docs, tests, migrations, smoke evidence, visual checks, accessibility, performance, audit, rollback, or signoff are missing or stale.
    - Store evidence paths, last verified date, responsible owner, and unresolved risk notes in release documentation.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

Loads planning coverage note:
- Loads is complete at the planning level and should not receive more Loads planning tasks unless implementation exposes a concrete production gap.
- Covered areas: real route-backed lifecycle, detail page, stops, carrier assignment, rate confirmation, accessorials, exceptions, appointments, generated documents, bulk operations, conflict handling, visibility/redaction, financial readiness, tracking readiness, STLoads readiness, audit timeline, filters/search, export review, route failure matrix, visual contract, templates, draft recovery, amendments, cancellation, closeout, reference governance, commodity/equipment validation, customer/facility rules, messaging/notifications, claims/OS&D, retention/legal hold, analytics, import quality, customer portal contract, tablet check, and final production gate.
- Do not add duplicate Loads tasks for these items; continue by implementing the existing Loads tasks or adding only newly discovered defects.

132. [ ] Add Tasks v1 production surface.
    - Build route-backed queues for My Tasks, Team Queue, Due Soon, Overdue, Blocked, Unassigned, Escalated, Completed, and Archived.
    - Ensure task rows are company-scoped, permission-aware, and never populated with placeholder or demo data outside approved demo accounts.
    - Add empty, loading, error, and no-results states that give operators a clear next action.
    - Add tests for queue counts, tenant isolation, permission visibility, empty states, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

133. [ ] Add Tasks lifecycle state machine.
    - Support open, assigned, in progress, waiting, blocked, escalated, completed, canceled, and archived states.
    - Validate all state transitions with actor, company, timestamp, reason, source record, idempotency key, and audit event.
    - Prevent invalid transitions, stale updates, unauthorized completions, and completion of blocked tasks without a resolution reason.
    - Add tests for valid transitions, invalid transitions, stale state handling, idempotency, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

134. [ ] Add Tasks source-record linking.
    - Link tasks to loads, tracking records, documents, EDI tenders, load board posts, LTL orders, customers, carriers, shippers, locations, assets, invoices, and claims where permitted.
    - Show a clean related-record inspector with plain-English labels and safe navigation to the source record.
    - Hide restricted records and fields instead of exposing raw IDs, internal routes, margin, private notes, or cross-company data.
    - Add tests for cross-module links, missing records, restricted records, tenant isolation, and safe navigation.
    - Record every new or changed route in `apiroutes.md`.

135. [ ] Add Tasks assignment and ownership rules.
    - Support owner, team, backup owner, watchers, supervisor, reassignment reason, assignment history, and unassigned queue handling.
    - Enforce role-based permissions for assigning, reassigning, watching, and escalating tasks.
    - Show workload and ownership context without exposing restricted user or customer data.
    - Add tests for assignment, reassignment, watcher updates, unassigned queues, workload visibility, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

136. [ ] Add Tasks SLA and business-hours rules.
    - Support due dates, priorities, due-soon windows, overdue status, paused timers, customer-specific SLAs, team SLAs, and business-hours calendars.
    - Make SLA calculations timezone safe and consistent across queues, details, notifications, exports, and Command Center summaries.
    - Require clear plain-English explanations when a task is due, overdue, paused, or escalated.
    - Add tests for timezone handling, business-hours calendars, SLA thresholds, pause/resume, due-soon queues, and overdue queues.
    - Record every new or changed route in `apiroutes.md`.

137. [ ] Add Tasks dependency and blocker workflow.
    - Allow tasks to depend on other tasks, source record states, missing documents, tracking updates, tender responses, billing holds, or approval steps.
    - Track blocker reason, blocking source, unblock criteria, owner, due time, and resolution notes.
    - Prevent dependency cycles and clearly explain why a task cannot be completed yet.
    - Add tests for dependency creation, cycle prevention, blocked-state enforcement, unblock criteria, and completion after resolution.
    - Record every new or changed route in `apiroutes.md`.

138. [ ] Add Tasks templates and recurrences.
    - Support approved templates with name, scope, owner/team defaults, priority, SLA, checklist items, source module, and version.
    - Support recurrence rules for operational follow-ups without creating duplicates or stale tasks.
    - Allow disabling templates and preserving historical task lineage.
    - Add tests for template creation, template versioning, recurrence generation, duplicate prevention, disabled templates, and permissions.
    - Record every new or changed route in `apiroutes.md`.

139. [ ] Add Tasks bulk action review.
    - Support bulk assign, reassign, status update, priority change, due-date change, archive, export, and linked-task creation.
    - Show a review step with affected, skipped, blocked, stale, and permission-denied records before applying changes.
    - Make bulk actions idempotent and auditable.
    - Add tests for bulk previews, partial success, skipped rows, blocked rows, idempotency, permission denial, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

140. [ ] Add Tasks notifications and mentions.
    - Support in-app notifications, email notifications, watcher notifications, mentions, due-soon reminders, overdue reminders, escalation notices, and assignment notices.
    - Respect user notification preferences, quiet hours where configured, and customer/internal visibility contracts.
    - Redact restricted data from notification payloads and failure logs.
    - Add tests for notification delivery, preference suppression, retry handling, mention visibility, redaction, and permission boundaries.
    - Record every new or changed route in `apiroutes.md`.

141. [ ] Add Tasks attachments and evidence.
    - Allow permitted users to attach documents, photos, files, source links, and evidence references to tasks.
    - Show document state, source, uploaded by, upload time, and whether the file is safe to use before download or export.
    - Prevent unauthorized upload, download, removal, or cross-company attachment access.
    - Add tests for upload, link, download, remove, unsafe-file handling, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

142. [ ] Add Tasks comments and internal notes.
    - Support internal comments, pinned comments, mentions, edit history, redaction, and resolution notes.
    - Keep customer-visible, carrier-visible, accounting-only, and internal-only data separated by the same visibility contract used elsewhere.
    - Ensure comments cannot leak margin, private contact details, audit metadata, or restricted override details.
    - Add tests for comment creation, edit history, pinned comments, redaction, mention permissions, and visibility allowlists.
    - Record every new or changed route in `apiroutes.md`.

143. [ ] Add Tasks cross-module workflows.
    - Support task creation and completion from Loads, Tracking, Documents, EDI/Tenders, Load Boards, LTL Orders, Customers, Carriers, Shippers, Locations, Assets, Accounting, and Command Center.
    - Add source-specific actions such as request tracking, resolve missing POD, review tender, follow up with carrier, clear billing hold, and confirm appointment.
    - Keep workflow buttons functional, permission-aware, and hidden when the action is not allowed.
    - Add tests for each source workflow, button action, permission denial, route response, and audit event.
    - Record every new or changed route in `apiroutes.md`.

144. [ ] Add Tasks supervisor review and escalation queue.
    - Support supervisor review for high-risk completions, overdue tasks, blocked tasks, disputed tasks, and escalated customer issues.
    - Track approve, reject, request changes, reassign, and resolve decisions with reason and audit history.
    - Keep the review queue sortable by urgency, SLA risk, customer priority, owner, and source module.
    - Add tests for escalation rules, review decisions, reassignment, permissions, sorting, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

145. [ ] Add Tasks duplicate detection and merge/link workflow.
    - Detect likely duplicate tasks by source record, task type, owner, due time, reference numbers, and open blocker state.
    - Allow permitted users to merge, link, suppress, or keep duplicates with a reason.
    - Preserve audit history and avoid losing comments, attachments, and source links during merge.
    - Add tests for duplicate detection, merge behavior, linked tasks, suppression, permission denial, and audit preservation.
    - Record every new or changed route in `apiroutes.md`.

146. [ ] Add Tasks stale data and multi-user conflict protection.
    - Detect stale task edits, concurrent updates, source record changes, and deleted or archived source records before saving.
    - Preserve user drafts and show a clear conflict resolution path.
    - Prevent silent overwrites and duplicate submissions.
    - Add tests for stale edits, concurrent updates, source-record changes, draft preservation, retry behavior, and idempotency.
    - Record every new or changed route in `apiroutes.md`.

147. [ ] Add Tasks import and legacy migration quality.
    - Support CSV or API task import where needed with validation, row-level errors, source lineage, rollback plan, and duplicate detection.
    - Reject incomplete, unsafe, cross-company, or unsupported imported tasks with plain-English errors.
    - Record import actor, company, source file, row number, and correlation ID.
    - Add tests for valid imports, invalid rows, duplicate rows, rollback, tenant isolation, and import audit events.
    - Record every new or changed route in `apiroutes.md`.

148. [ ] Add Tasks search, filtering, and export polish.
    - Support filtering by owner, team, status, priority, due date, SLA state, source module, source record, customer, carrier, blocker, watcher, and created date.
    - Support CSV and Excel exports with readable headers, applied-filter summary, generated timestamp, redaction, and stable column order.
    - Keep exported data aligned with on-screen permissions and visibility contracts.
    - Add tests for filters, combined filters, pagination, CSV export, Excel export, redaction, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

149. [ ] Add Tasks audit, retention, archival, and legal hold.
    - Record audit events for create, update, assign, reassign, comment, attach, escalate, complete, cancel, archive, restore, export, and delete attempts.
    - Apply retention, archival, deletion, and legal-hold rules consistently across UI, API, exports, and background jobs.
    - Prevent unauthorized hard deletes and preserve required evidence.
    - Add tests for audit timelines, retention policy, archive/restore, legal hold, delete denial, and export audit.
    - Record every new or changed route in `apiroutes.md`.

150. [ ] Add Tasks observability and route failure matrix.
    - Track latency, error rate, queue depth, notification failures, bulk-action failures, import failures, stale updates, and permission denials.
    - Ensure all normal permitted-user task routes avoid 401, 403, and 500 responses and return actionable errors when something fails.
    - Add route-level correlation IDs and dashboard-ready metrics for production monitoring.
    - Add tests for route failures, correlation IDs, degraded states, retryable errors, and observability payloads.
    - Record every new or changed route in `apiroutes.md`.

151. [ ] Clean Tasks visual contract and tablet behavior.
    - Make the Tasks tab match the production visual contract with clear outlines, dense professional spacing, readable tables, non-cartoon controls, and no raw API labels in visible cards.
    - Ensure all buttons look like buttons, all links that act like commands are restyled as commands, and all controls have hover, focus, disabled, loading, and success/error states.
    - Verify desktop and tablet layouts have no overlapping text, clipped labels, broken horizontal scrolling, or inaccessible inspector content.
    - Add tests or visual checks for core layout states, button availability, no raw API text, no overlap, and keyboard focus order.
    - Record every new or changed route in `apiroutes.md`.

152. [ ] Add final Tasks production acceptance gate.
    - Require route documentation, permission tests, smoke coverage, export verification, audit verification, notification verification, no demo rows outside approved demo accounts, no raw API labels, no broken navigation, no inaccessible controls, and no failed permitted-user routes before Tasks is considered production ready.
    - Include acceptance evidence for desktop and tablet layouts, empty states, loading states, error states, queue views, detail views, source navigation, bulk actions, exports, and audit events.
    - Add tests for the final Tasks acceptance checklist.
    - Record every new or changed route in `apiroutes.md`.

153. [ ] Add Tasks saved views by role.
    - Add dispatcher, supervisor, billing, tracking, manager, and personal saved views with company scope, user scope, default view selection, and reset behavior.
    - Persist filters, columns, sort order, queue, density, and visible modules without leaking another user's or company's preferences.
    - Add tests for view create, update, reset, default selection, permission boundaries, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

154. [ ] Add Tasks calendar view.
    - Add calendar and agenda views for due today, overdue, upcoming, SLA windows, appointments, recurring tasks, and escalation deadlines.
    - Keep calendar calculations timezone safe and aligned with business-hours SLA rules.
    - Add tests for due-date grouping, recurring tasks, timezone boundaries, business-hours windows, filters, permissions, and empty states.
    - Record every new or changed route in `apiroutes.md`.

155. [ ] Add Tasks checklists.
    - Add task-level checklist items with required steps, optional steps, evidence requirements, completion blockers, owner, due time, and audit history.
    - Prevent task completion when required checklist items or required evidence are missing.
    - Add tests for checklist create, update, required completion, evidence validation, blocked completion, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

156. [ ] Add Tasks type taxonomy.
    - Replace uncontrolled task type entry with standardized operational types for tracking, document, billing, carrier, customer, tender, load, LTL, exception, compliance, and follow-up work.
    - Map task type to allowed source modules, required fields, default priority, default SLA, default owner rules, and available actions.
    - Add tests for valid type selection, invalid type rejection, type-specific required fields, defaulting behavior, permissions, and migration compatibility.
    - Record every new or changed route in `apiroutes.md`.

157. [ ] Add Tasks priority rules.
    - Define Normal, High, Critical, Revenue Risk, Customer Risk, and SLA Risk priority behavior with clear sorting, escalation, notification, and bulk-action rules.
    - Prevent users from silently downgrading critical or customer-risk work without permission and reason.
    - Add tests for priority assignment, downgrade denial, priority sorting, escalation impact, notification impact, and audit events.
    - Record every new or changed route in `apiroutes.md`.

158. [ ] Add Tasks shift handoff.
    - Add a shift handoff view showing open tasks, blocked tasks, overdue work, owner notes, next safe action, high-risk customers, and unresolved escalations.
    - Allow operators to add handoff notes without exposing restricted internal, financial, or cross-company data.
    - Add tests for handoff generation, note creation, visibility redaction, filter behavior, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

159. [ ] Add Tasks undo and safe mutation feedback.
    - After assignment, status change, due-date update, priority update, comment, attachment, and bulk action, show what changed and the next safe action.
    - Support safe undo where business rules allow it and require a corrective action path where undo is not allowed.
    - Add tests for success feedback, undoable changes, non-undoable changes, stale undo denial, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

160. [ ] Add Tasks webhook and event publishing.
    - Publish internal events for task created, assigned, reassigned, escalated, blocked, unblocked, checklist completed, comment added, attachment added, completed, canceled, and archived.
    - Make events idempotent, tenant-scoped, redacted, correlated, retryable, and safe for downstream workflows.
    - Add tests for event payloads, idempotency, redaction, retry behavior, tenant isolation, and failure handling.
    - Record every new or changed route in `apiroutes.md`.

161. [ ] Add Tasks API contract versioning.
    - Version task API request and response contracts used by Tasks, Command Center, Dashboard, Search, Loads, Tracking, Documents, EDI/Tenders, Load Boards, LTL, and Accounting.
    - Document required fields, optional fields, deprecated fields, response envelopes, errors, pagination, sorting, filtering, idempotency, and correlation IDs.
    - Add contract tests for current clients, backward-compatible changes, invalid payloads, error envelopes, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

162. [ ] Add Tasks feature degradation policy.
    - Ensure Tasks still loads safely when notifications, export, search, attachments, saved views, calendar, webhook publishing, or linked-source fetches are degraded.
    - Show plain-English degraded-state messages and hide unsafe actions until the dependent feature recovers.
    - Add tests for each degraded dependency, disabled actions, fallback loading, retry behavior, observability, and permission-safe errors.
    - Record every new or changed route in `apiroutes.md`.

163. [ ] Add Tasks performance targets.
    - Define and enforce production targets for queue load, search, filter apply, inspector load, bulk preview, bulk apply, export generation, saved view load, and calendar load.
    - Add indexes, pagination, query limits, and payload caps where needed to keep large companies usable.
    - Add tests or benchmarks for route latency, pagination stability, export limits, large queues, query plans, and timeout behavior.
    - Record every new or changed route in `apiroutes.md`.

164. [ ] Add Tasks negative test script.
    - Add automated coverage for unauthorized access, cross-company access, stale update, invalid transition, duplicate bulk submit, missing source record, invalid source link, restricted export, and blocked completion.
    - Make the script runnable in CI and usable as a pre-release smoke check.
    - Add tests for expected failures, expected error envelopes, correlation IDs, redaction, and no accidental 500 responses.
    - Record every new or changed route in `apiroutes.md`.

165. [ ] Add Tasks runbook and recovery workflow.
    - Document operator and engineering recovery steps when task queues stop updating, task counts disagree, notifications fail, exports fail, background jobs stall, or source links break.
    - Include diagnosis commands, route checks, rollback notes, monitoring links, known safe retries, escalation owner, and customer communication guidance.
    - Add tests or validation checks for runbook route references, smoke commands, monitoring labels, and rollback links.
    - Record every new or changed route in `apiroutes.md`.

166. [ ] Add Tasks production signoff checklist.
    - Add a final signoff checklist covering route documentation, permissions, migrations, smoke tests, exports, visual checks, accessibility, performance, observability, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for signoff pass, signoff failure, stale evidence, missing owner, missing route docs, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

167. [ ] Add Tasks count reconciliation.
    - Reconcile sidebar badges, queue cards, table totals, Dashboard counts, Command Center counts, and API totals for the same task scope.
    - Show a degraded-state warning when counts are stale or temporarily inconsistent instead of silently showing conflicting totals.
    - Add tests for matching counts, filtered counts, stale counts, cross-module counts, tenant isolation, and count refresh behavior.
    - Record every new or changed route in `apiroutes.md`.

168. [ ] Add Tasks detail route.
    - Add a direct reload-safe detail route for a single task with summary, source links, checklist, comments, attachments, audit, and available actions.
    - Handle missing tasks, archived tasks, restricted tasks, deleted source records, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, source navigation, missing task, restricted task, archived task, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

169. [ ] Add Tasks quick create.
    - Add quick task creation from global header, Command Center, Loads, Tracking, Documents, EDI/Tenders, Load Boards, LTL Orders, Customers, Carriers, Shippers, Locations, Assets, and Search.
    - Prefill source record, company, owner/team defaults, task type, priority, due date, and visibility based on context and permissions.
    - Add tests for required-field validation, source prefill, owner defaults, permission denial, duplicate prevention, idempotency, and audit events.
    - Record every new or changed route in `apiroutes.md`.

170. [ ] Add Tasks customer-specific escalation rules.
    - Support VIP, strategic, restricted, high-risk, and customer-specific escalation paths, response windows, notification recipients, and supervisor rules.
    - Ensure customer escalation rules apply consistently in queues, detail view, Command Center, Dashboard, notifications, exports, and shift handoff.
    - Add tests for customer rule matching, default fallback, escalation timing, notification routing, redaction, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

171. [ ] Add Tasks deactivated-user reassignment.
    - Detect open tasks owned by deactivated, suspended, removed, or permission-reduced users.
    - Provide safe reassignment to backup owner, team queue, supervisor, or configured fallback owner with audit history.
    - Add tests for user deactivation, permission loss, reassignment fallback, unassigned fallback, notification, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

172. [ ] Add Tasks mobile and tablet action bar.
    - Keep high-use task actions reachable on smaller screens, including assign, reassign, update status, block, unblock, comment, attach evidence, escalate, complete, and archive.
    - Prevent hidden destructive actions, clipped buttons, overlapping labels, inaccessible inspector controls, and unsafe horizontal-only workflows.
    - Add tests or visual checks for tablet layout, mobile-width fallback, keyboard focus, touch target size, disabled states, loading states, and no overlap.
    - Record every new or changed route in `apiroutes.md`.

173. [ ] Add Tasks print and PDF summary.
    - Generate printable and PDF task summaries for shift handoff, supervisor review, customer issue review, and internal operations review.
    - Include readable headers, task context, source record, owner, due state, checklist, comments allowed for the audience, attachments list, and audit references.
    - Redact restricted internal, financial, personal, customer, carrier, audit, and cross-company data.
    - Add tests for PDF generation, print formatting, redaction, permissions, empty sections, and export audit.
    - Record every new or changed route in `apiroutes.md`.

174. [ ] Add Tasks data quality dashboard.
    - Surface missing owner, missing due date, invalid source link, orphaned task, stale blocked state, overdue without owner, duplicate candidate, missing required evidence, and failed notification states.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

175. [ ] Add Tasks source deletion and archive behavior.
    - Define what happens when a linked load, document, tender, tracking record, load board post, LTL order, customer, carrier, shipper, location, asset, invoice, or claim is archived, canceled, deleted, merged, or restricted.
    - Preserve task history while preventing broken links, unsafe completion, stale actions, and restricted source leakage.
    - Add tests for each source state, broken-link handling, archived-source handling, deleted-source handling, merge handling, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

176. [ ] Add Tasks automation kill switch.
    - Add company-scoped and system-scoped controls to disable noisy task automation, auto-created tasks, escalation automation, recurrence generation, webhook publishing, and notification automation.
    - Show operators which automation is paused and why, without exposing restricted configuration details.
    - Add tests for kill switch enable, disable, partial disable, automation suppression, manual task continuity, permissions, observability, and audit events.
    - Record every new or changed route in `apiroutes.md`.

177. [ ] Add Tasks customer and account sensitivity labels.
    - Support strategic account, VIP, restricted, escalated, payment-risk, compliance-sensitive, and privacy-sensitive labels where permitted.
    - Use labels for prioritization, escalation, redaction, saved views, shift handoff, and supervisor review without exposing restricted private data.
    - Add tests for label assignment, label visibility, queue behavior, escalation behavior, redaction, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

178. [ ] Add Tasks accessibility pass.
    - Verify keyboard-only task workflows for queue navigation, filters, detail route, quick create, bulk review, comments, attachments, checklist completion, and exports.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard navigation, focus traps, labels, contrast, reduced motion, form errors, and modal behavior.
    - Record every new or changed route in `apiroutes.md`.

179. [ ] Add Load Boards v1 production surface.
    - Build route-backed views for Posted, Queued, Booked, Failed, Withdrawn, Closed, Needs Action, and Webhook Issues.
    - Ensure each view is company-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

180. [ ] Add STLoads integration contract.
    - Define exact create, update, withdraw, retry, close, webhook, status mapping, payload redaction, and provider error behavior.
    - Keep STLoads as the loadboard of record while preventing provider internals and raw payloads from leaking into operator UI.
    - Add tests for request contracts, response contracts, status mapping, error mapping, idempotency, redaction, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

181. [ ] Add Load Boards posting readiness.
    - Block unsafe posts when carrier, customer, equipment, lane, rate, appointment, document, compliance, customer rule, facility rule, or visibility data is incomplete.
    - Show plain-English readiness blockers and the safest next action for the operator.
    - Add tests for each readiness blocker, permission redaction, blocked posting, readiness refresh, and audit events.
    - Record every new or changed route in `apiroutes.md`.

182. [ ] Add Load Boards posting lifecycle.
    - Support draft, queued, posted, refreshed, booked, failed, withdrawn, expired, closed, and canceled states with validated transitions.
    - Record actor, company, source load, provider record, reason, timestamp, idempotency key, and audit event for each mutation.
    - Add tests for lifecycle transitions, invalid transitions, stale state, provider failure, retry behavior, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

183. [ ] Add Load Boards duplicate posting prevention.
    - Prevent repeated active postings for the same load, lane, customer rule, provider state, and visibility profile unless explicitly permitted.
    - Detect duplicate candidates before create, retry, refresh, and bulk posting.
    - Add tests for duplicate detection, allowed reposts, blocked duplicates, bulk duplicate handling, idempotency, and audit events.
    - Record every new or changed route in `apiroutes.md`.

184. [ ] Add Load Boards carrier response workflow.
    - Support view, accept, reject, counter, ask question, expire, assign owner, and convert carrier response into load work where permitted.
    - Link responses to load, carrier, contact, rate, lane, documents, tasks, and audit history.
    - Add tests for response actions, conversion behavior, permission denial, stale response handling, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

185. [ ] Add Load Boards customer posting profiles.
    - Add customer-specific rules for what may be posted, required approval, allowed lanes, blocked carriers, visibility restrictions, rate display, and expiration behavior.
    - Enforce posting profiles in create, retry, refresh, bulk posting, exports, and inspector views.
    - Add tests for profile matching, default fallback, blocked posting, redaction, bulk enforcement, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

186. [ ] Add Load Boards lane confidentiality.
    - Hide sensitive customers, facilities, rates, notes, exact locations, contact details, commodities, and restricted lane details when required.
    - Apply confidentiality rules consistently to postings, previews, exports, carrier responses, webhooks, inspector, and audit summaries.
    - Add tests for lane redaction, exact-location hiding, rate hiding, restricted customer handling, export redaction, and permission boundaries.
    - Record every new or changed route in `apiroutes.md`.

187. [ ] Add Load Boards provider outage mode.
    - Show degraded-state messaging when STLoads is down, delayed, partially unavailable, rate-limited, or returning inconsistent webhook data.
    - Disable unsafe actions while preserving read-only visibility, local audit evidence, and safe retry guidance.
    - Add tests for outage detection, degraded UI, disabled actions, safe retries, recovery behavior, observability, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

188. [ ] Add Load Boards emergency stop.
    - Add company-scoped and system-scoped controls to pause all board posting, retry automation, refresh automation, webhook-driven mutation, and bulk posting.
    - Show operators when posting automation is paused and why without exposing restricted configuration details.
    - Add tests for emergency stop enable, disable, partial pause, automation suppression, manual safe actions, permissions, observability, and audit events.
    - Record every new or changed route in `apiroutes.md`.

189. [ ] Add Load Boards manager approval for risky posts.
    - Require manager approval for high-value, restricted, sensitive, compliance-blocked, customer-risk, margin-risk, or exception loads.
    - Track requested by, approved by, rejected by, reason, expiration, source load, and posting outcome.
    - Add tests for approval request, approve, reject, expiration, posting after approval, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

190. [ ] Add Load Boards webhook security and idempotency.
    - Verify webhook source, signature or trusted credential, provider event identity, company mapping, replay protection, and idempotency before applying changes.
    - Deduplicate inbound events and preserve ignored, rejected, failed, and applied event evidence.
    - Add tests for valid webhook, invalid source, replay, duplicate event, bad company mapping, retry handling, redaction, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

191. [ ] Clean Load Boards operator language.
    - Replace raw provider statuses, enum labels, route names, `/api` text, SQL-like labels, and computer-speak with plain-English operator language.
    - Keep technical details available only behind permissioned diagnostics or audit views.
    - Add tests or visual checks for visible copy in cards, tabs, tables, inspector, empty states, errors, exports, and action bars.
    - Record every new or changed route in `apiroutes.md`.

192. [ ] Add Load Boards bulk posting review.
    - Add a review step before bulk post, retry, withdraw, close, refresh, owner assignment, and export actions.
    - Show affected, skipped, blocked, duplicate, stale, unsafe, permission-denied, and provider-degraded records before applying changes.
    - Add tests for bulk preview, partial success, blocked rows, duplicate rows, provider outage, idempotency, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

193. [ ] Add Load Boards posting audit evidence.
    - Preserve immutable evidence of what was posted, when, by whom, to which provider, with what redacted payload summary, result, response, and correlation ID.
    - Make audit evidence searchable and linked to load, carrier response, tasks, disputes, and exports where permitted.
    - Add tests for evidence creation, redaction, search, linking, permission denial, retention, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

194. [ ] Add Load Boards dispute evidence snapshots.
    - Preserve board state snapshots for rate disputes, booking disputes, customer disputes, carrier disputes, provider disputes, and post-withdrawal questions.
    - Include posting state, response state, timestamps, redacted payload summary, operator action, provider response, and linked documents.
    - Add tests for snapshot creation, retention, redaction, export, permission denial, and dispute linkage.
    - Record every new or changed route in `apiroutes.md`.

195. [ ] Add Load Boards analytics.
    - Track post-to-book time, failure rate, retry success, withdraw rate, stale postings, carrier engagement, lane performance, customer profile performance, and provider reliability.
    - Support filters by customer, carrier, lane, equipment, owner, provider state, date range, failure reason, and posting profile where permitted.
    - Add tests for analytics calculation, filters, aggregation redaction, tenant isolation, empty analytics, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

196. [ ] Add Load Boards route failure matrix.
    - Cover list, detail, create, retry, withdraw, close, refresh, bulk, webhook, carrier response, approval, export, settings, diagnostics, and analytics routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, server failure, unavailable, and provider failure states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

197. [ ] Clean Load Boards visual contract.
    - Make Load Boards tabs, buttons, cards, tables, filters, inspector, empty states, and action bars match the production Saber visual contract.
    - Use clearer outlines, professional tab styling, command-style buttons instead of HTML-looking links, stable table widths, and no overlapping text.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

198. [ ] Add Load Boards post-deploy smoke.
    - Add deployed-app smoke coverage for loading Load Boards, filtering views, selecting rows, inspector hydration, posting readiness, create, retry, withdraw, webhook display, exports, bulk review, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

199. [ ] Add Load Boards posting expiration rules.
    - Support auto-expiration by customer, lane, pickup time, delivery time, equipment type, provider age, posting profile, and manager override.
    - Show expiration timing and reason in the row, inspector, detail view, exports, and audit timeline.
    - Add tests for expiration calculation, timezone handling, customer profile rules, manual override, expired-state transition, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

200. [ ] Add Load Boards repost workflow.
    - Support safe repost after withdrawn, expired, failed, closed, or booked-canceled states when the source load and posting profile still allow it.
    - Require review of changed lane, rate, carrier, customer, appointment, document, and visibility data before reposting.
    - Add tests for allowed repost, blocked repost, changed-data review, duplicate prevention, idempotency, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

201. [ ] Add Load Boards carrier response dedupe.
    - Prevent duplicate carrier responses from repeated webhook events, provider retries, browser retries, and manual refresh.
    - Preserve duplicate evidence without creating duplicate assignments, duplicate tasks, duplicate notifications, or duplicate audit outcomes.
    - Add tests for duplicate webhook response, duplicate manual response, retry dedupe, stale response dedupe, idempotency keys, and audit evidence.
    - Record every new or changed route in `apiroutes.md`.

202. [ ] Add Load Boards rate visibility rules.
    - Define when rates are shown, hidden, rounded, capped, manager-only, customer-profile controlled, carrier-profile controlled, or omitted from public postings.
    - Apply rate visibility consistently to posting preview, provider payload, carrier responses, rows, inspector, exports, analytics, and audit summaries.
    - Add tests for rate display, rate hiding, manager-only rates, rounded rates, export redaction, provider payload redaction, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

203. [ ] Add Load Boards contact masking.
    - Protect dispatcher, customer, facility, carrier, driver, and private contact details on public postings and exports unless explicitly permitted.
    - Apply masking to previews, provider payloads, carrier responses, webhook records, inspector, diagnostics, and dispute evidence.
    - Add tests for contact masking, allowed contact display, export redaction, provider payload redaction, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

204. [ ] Add Load Boards posting preview.
    - Show exactly what will be visible externally before publish, including lane, equipment, timing, rate visibility, contact visibility, notes, documents, and expiration.
    - Highlight hidden fields, restricted fields, customer-profile rules, and manager-approval blockers before submission.
    - Add tests for preview rendering, redaction, profile enforcement, approval blockers, stale preview refresh, permissions, and no raw provider payload leakage.
    - Record every new or changed route in `apiroutes.md`.

205. [ ] Add Load Boards provider reconciliation.
    - Compare local posting state against STLoads state and flag mismatches, missing provider records, stale local records, missing webhook events, and provider-side changes.
    - Provide safe reconciliation actions such as refresh, mark stale, request review, withdraw local, close local, or manager correction where permitted.
    - Add tests for matching state, mismatched state, missing provider record, missing local record, safe correction, permissions, observability, and audit events.
    - Record every new or changed route in `apiroutes.md`.

206. [ ] Add Load Boards aged posting cleanup.
    - Identify stale posted, queued, failed, refreshed, and webhook-pending records that need withdraw, refresh, close, retry, or manager review.
    - Support filtered cleanup queues and safe bulk review without automatically mutating risky records.
    - Add tests for stale detection, cleanup suggestions, bulk review, blocked cleanup, permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

207. [ ] Add Load Boards booked-to-load handoff.
    - When a board response is booked, update load assignment, carrier context, rate context, documents, tracking readiness, tasks, and audit safely and idempotently.
    - Prevent double assignment, stale booking, restricted carrier assignment, or unsafe overwrite of existing dispatch work.
    - Add tests for booked handoff, duplicate booking, canceled booking, stale load, existing carrier conflict, permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

208. [ ] Add Load Boards manual correction workflow.
    - Allow managers to correct local/provider mismatches with reason, evidence, linked source record, and immutable audit history.
    - Limit corrections to approved fields and prevent changes that would hide real provider failures or alter financial evidence unsafely.
    - Add tests for allowed correction, denied correction, required reason, evidence linking, permission denial, audit immutability, and observability.
    - Record every new or changed route in `apiroutes.md`.

209. [ ] Add Load Boards notification routing.
    - Notify owner, dispatcher, manager, tracking, billing, document owner, customer team, or support on booking, failure, stale post, withdrawal, dispute, provider outage, and approval events where configured.
    - Respect notification preferences, customer profile rules, quiet hours where configured, and redaction contracts.
    - Add tests for notification routing, preference suppression, escalation, redaction, retry handling, failed delivery, and audit events.
    - Record every new or changed route in `apiroutes.md`.

210. [ ] Add Load Boards board-specific permissions.
    - Separate permissions for view, post, retry, refresh, withdraw, close, approve, see rates, see diagnostics, export, correct mismatches, manage profiles, and use emergency stop.
    - Enforce permissions consistently across UI controls, routes, bulk actions, exports, diagnostics, webhooks, and analytics.
    - Add tests for each permission, hidden actions, denied routes, cross-company isolation, export redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

211. [ ] Add Load Boards support diagnostics panel.
    - Add a permissioned diagnostics panel with provider IDs, correlation IDs, webhook history, retry history, last sync, last provider error, idempotency keys, and reconciliation status.
    - Keep diagnostics hidden from normal operators and redact payloads, contacts, rates, and restricted customer data.
    - Add tests for diagnostics visibility, redaction, route access, missing diagnostics, provider outage diagnostics, and audit access logging.
    - Record every new or changed route in `apiroutes.md`.

212. [ ] Add Load Boards export controls.
    - Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, and route/audit references.
    - Prevent restricted rates, contacts, customer details, provider payloads, and cross-company records from exporting.
    - Add tests for CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

213. [ ] Add Load Boards accessibility pass.
    - Verify keyboard navigation, focus states, screen-reader labels, contrast, reduced motion, form errors, modal behavior, table semantics, and action confirmation flows.
    - Cover posting preview, bulk review, carrier response actions, diagnostics, exports, emergency stop, manager approval, and inspector navigation.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

214. [ ] Add Tracking v1 production surface.
    - Build route-backed views for active loads, stale updates, late risk, missed check-ins, provider issues, geofence events, exceptions, delivered, and delivered-unverified work.
    - Ensure every view is company-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

215. [ ] Add Tracking detail route.
    - Add a reload-safe detail route with timeline, stops, ETA, source load, carrier, provider, documents, tasks, exceptions, accessorial evidence, and audit.
    - Handle missing tracking records, restricted loads, archived loads, deleted source records, provider gaps, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, timeline hydration, source navigation, missing record, restricted record, provider gaps, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

216. [ ] Add Tracking provider integration contract.
    - Define contracts for manual check calls, carrier updates, telematics, webhooks, geofence events, ETA providers, and fallback behavior.
    - Map provider statuses into operator-safe tracking states without exposing raw provider labels or payloads in normal UI.
    - Add tests for provider request contracts, response contracts, status mapping, fallback behavior, idempotency, redaction, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

217. [ ] Add Tracking manual check-call workflow.
    - Capture call outcome, next check-in time, carrier contact, driver response, location confidence, ETA, notes, evidence, owner, and audit history.
    - Support no answer, left message, driver unavailable, carrier update, customer update required, and escalation outcomes.
    - Add tests for check-call creation, required fields, next check-in calculation, permission denial, redaction, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

218. [ ] Add Tracking ETA and late-risk model.
    - Calculate pickup risk, delivery risk, appointment risk, dwell risk, stale update risk, missed check-in risk, and customer escalation risk.
    - Make risk calculations timezone safe and consistent across Tracking, Loads, Dashboard, Command Center, Search, Tasks, notifications, and exports.
    - Add tests for ETA calculation, late-risk thresholds, appointment windows, stale updates, timezone boundaries, customer rules, and permission redaction.
    - Record every new or changed route in `apiroutes.md`.

219. [ ] Add Tracking geofence rules.
    - Support facility arrival candidates, departure candidates, dwell detection, confidence score, suppression rules, false-positive handling, and manual confirmation.
    - Link geofence behavior to facility rules, stop status, detention evidence, tracking timeline, and customer visibility rules.
    - Add tests for arrival detection, departure detection, false-positive suppression, manual confirmation, confidence thresholds, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

220. [ ] Add Tracking stale update detection.
    - Support customer, carrier, lane, facility, equipment, team, and load-specific tracking cadence rules.
    - Escalate stale updates with owner, due time, next safe action, notification routing, and task creation where configured.
    - Add tests for cadence matching, stale detection, escalation, task creation, notification suppression, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

221. [ ] Add Tracking exception workflow.
    - Support no response, late pickup, late delivery, wrong location, provider outage, geofence mismatch, detention risk, missed appointment, and customer escalation exceptions.
    - Track exception reason, severity, owner, due time, linked load, linked stop, evidence, customer visibility, resolution, and audit history.
    - Add tests for exception creation, resolution, escalation, linked evidence, visibility redaction, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

222. [ ] Add Tracking customer visibility contract.
    - Define which tracking fields customers may see for status, ETA, stop progress, delays, documents, and exceptions.
    - Define internal-only fields including precise coordinates, provider payloads, contacts, internal notes, cost data, audit fields, confidence scores, and override details.
    - Add tests for customer visibility allowlists, denylists, export redaction, notification redaction, portal-ready payloads, and cross-company isolation.
    - Record every new or changed route in `apiroutes.md`.

223. [ ] Add Tracking privacy and consent policy.
    - Track driver/location consent, coordinate masking, retention windows, restricted coordinate handling, provider data limits, and privacy-safe audit summaries.
    - Prevent unauthorized access to precise location, contact data, consent records, and provider payloads.
    - Add tests for consent checks, coordinate masking, restricted coordinate access, retention behavior, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

224. [ ] Add Tracking-to-load state sync.
    - Sync arrival, departure, in transit, delivered, delivered-unverified, exception, and closeout readiness into the linked load safely and idempotently.
    - Prevent unsafe overwrite of manually confirmed load states and preserve source evidence for each synced state.
    - Add tests for state sync, duplicate sync, stale sync, manual override protection, closeout readiness, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

225. [ ] Add Tracking-to-billing handoff.
    - Send detention, layover, truck ordered not used, missed appointment, lumper delay, facility delay, and other accessorial evidence toward accounting workflows.
    - Include timeline, timestamps, reason codes, documents, geofence evidence, check calls, customer visibility, and audit references.
    - Add tests for evidence package creation, billing handoff, duplicate prevention, permission denial, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

226. [ ] Add Tracking provider outage and degraded mode.
    - Show clear degraded-state messaging when tracking providers, telematics, geofence processing, ETA providers, webhooks, or database reads are down or delayed.
    - Preserve read-only visibility, manual check-call fallback, safe retries, and disabled unsafe actions.
    - Add tests for outage detection, degraded UI, manual fallback, disabled actions, retry behavior, recovery behavior, observability, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

227. [ ] Add Tracking bulk actions.
    - Support bulk request update, assign owner, escalate, mark verified, close verified, create task, export, and notify where permitted.
    - Require review of affected, skipped, blocked, stale, restricted, unsafe, and permission-denied records before applying changes.
    - Add tests for bulk preview, partial success, blocked rows, stale rows, idempotency, permissions, notifications, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

228. [ ] Add Tracking notifications.
    - Notify owner, dispatcher, customer team, carrier, manager, billing, documents, or support on stale update, late risk, missed check-in, arrival, departure, delivered, exception, and provider outage events.
    - Respect notification preferences, customer visibility rules, quiet hours where configured, and redaction contracts.
    - Add tests for notification routing, preference suppression, escalation, redaction, retry handling, failed delivery, and audit events.
    - Record every new or changed route in `apiroutes.md`.

229. [ ] Add Tracking analytics.
    - Track late reasons, dwell, stale update frequency, carrier responsiveness, provider uptime, check-call quality, customer escalation volume, detention frequency, and closeout quality.
    - Support filters by customer, carrier, lane, facility, provider, owner, team, equipment, exception reason, and date range where permitted.
    - Add tests for analytics calculation, filters, aggregation redaction, tenant isolation, empty analytics, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

230. [ ] Add Tracking route failure matrix.
    - Cover list, detail, manual update, check call, ETA, geofence, exceptions, bulk, notifications, visibility, provider health, analytics, export, and source-sync routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, server failure, unavailable, provider failure, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

231. [ ] Clean Tracking visual contract.
    - Make timelines, status chips, cards, tables, filters, inspector, empty states, and action bars match the production Saber visual contract.
    - Remove raw API text, raw provider labels, debug payload labels, overlapping tables, clipped dates, weak outlines, and computer-speak.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, timeline density, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

232. [ ] Add Tracking accessibility pass.
    - Verify keyboard timeline navigation, filters, inspector, modals, bulk review, manual check-call forms, exports, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

233. [ ] Add Tracking post-deploy smoke.
    - Add deployed-app smoke coverage for loading Tracking, filtering views, opening detail, manual update, check call, geofence event display, exception action, export, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

234. [ ] Add Tracking source confidence model.
    - Rank manual check calls, telematics, geofence events, provider webhooks, carrier updates, customer updates, and system-derived ETA by trust level, freshness, and source quality.
    - Show confidence in operator-safe language without exposing raw provider payloads or restricted scoring details.
    - Add tests for confidence ranking, stale source downgrade, conflicting source handling, permission redaction, export redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

235. [ ] Add Tracking conflicting update resolution.
    - Detect conflicts such as provider says delivered, manual check call says in transit, geofence says arrived, ETA says late, or customer says appointment changed.
    - Require safe resolution with selected source of truth, reason, evidence, owner, and audit history before syncing risky state changes.
    - Add tests for conflict detection, resolution, unresolved conflict blockers, source-of-truth selection, permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

236. [ ] Add Tracking correction workflow.
    - Allow manager-approved corrections for status, stop event, ETA, geofence interpretation, provider mismatch, source confidence, and customer-visible tracking state.
    - Require reason, evidence, linked source record, before/after values, and immutable audit history.
    - Add tests for allowed correction, denied correction, required reason, evidence linking, permission denial, audit immutability, and downstream sync behavior.
    - Record every new or changed route in `apiroutes.md`.

237. [ ] Add Tracking driver and contact masking by role.
    - Define role-specific visibility for driver name, driver phone, dispatcher contact, carrier contact, customer contact, facility contact, and private emergency contacts.
    - Apply masking consistently across Tracking, Loads, Dashboard, Command Center, Search, notifications, exports, customer-visible payloads, and audit summaries.
    - Add tests for each role, customer-visible redaction, carrier-visible redaction, internal visibility, export redaction, permission denial, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

238. [ ] Add Tracking map display rules.
    - Define when maps are shown, when coordinates are hidden, when locations are approximate, and how stale or low-confidence locations are displayed.
    - Prevent precise coordinate leakage for restricted loads, customers, facilities, drivers, or consent-limited tracking sources.
    - Add tests for map visibility, approximate location display, stale marker display, coordinate masking, permission denial, and customer-visible redaction.
    - Record every new or changed route in `apiroutes.md`.

239. [ ] Add Tracking offline manual fallback queue.
    - Add a queue of loads requiring manual check calls when providers, telematics, geofence processing, webhooks, or ETA services are unavailable.
    - Prioritize fallback work by late risk, customer priority, appointment time, stale duration, owner, and escalation state.
    - Add tests for outage queue creation, prioritization, manual fallback completion, provider recovery, duplicate prevention, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

240. [ ] Add Tracking closeout verification.
    - Require verified delivery evidence, POD, approved exception, or manager override before tracking can mark a load closeout-ready.
    - Link closeout readiness to documents, load status, billing readiness, customer visibility, exceptions, and audit timeline.
    - Add tests for closeout-ready calculation, missing POD blocker, approved exception override, manager override, duplicate closeout prevention, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

241. [ ] Add Tracking appointment reschedule linkage.
    - Create safe reschedule actions or tasks when late-risk, missed appointment, detention risk, or facility rules indicate an appointment must be changed.
    - Link reschedule status to load stops, facility contacts, customer notifications, carrier updates, tasks, and audit history.
    - Add tests for reschedule trigger, task creation, notification preview, stop update linkage, stale appointment handling, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

242. [ ] Add Tracking carrier score impact.
    - Feed tracking responsiveness, missed updates, stale frequency, late reasons, check-call quality, geofence reliability, and closeout quality into carrier performance where permitted.
    - Aggregate scoring without exposing restricted driver, contact, customer, or precise location data.
    - Add tests for score event creation, aggregation, redaction, tenant isolation, carrier visibility limits, and audit events.
    - Record every new or changed route in `apiroutes.md`.

243. [ ] Add Tracking customer notification review.
    - Preview outbound customer updates for delay, exception, ETA change, appointment change, delivered state, and missed check-in before sending where configured.
    - Show exactly what the customer will see and redact internal notes, precise coordinates, contacts, cost data, confidence scores, and provider payloads.
    - Add tests for preview rendering, approval/send workflow, redaction, notification suppression, failed delivery, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

244. [ ] Add Tracking data quality dashboard.
    - Surface orphaned updates, missing provider ID, missing stop link, impossible timestamps, duplicate events, conflicting sources, stale closeout, missing consent, and invalid coordinates.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

245. [ ] Add Tracking export controls.
    - Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, and route/audit references.
    - Prevent precise coordinates, private contacts, restricted customer data, provider payloads, cost data, confidence internals, and cross-company records from exporting.
    - Add tests for CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

246. [ ] Add LTL Orders v1 production surface.
    - Build route-backed views for Orders, Quotes, Pickup, In Transit, Exceptions, Missing POD, Billing Hold, Claims, and Completed.
    - Ensure every view is company-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

247. [ ] Add LTL Orders detail route.
    - Add a reload-safe order detail route with shipper, consignee, carrier, PRO, BOL, references, pallets, freight class, tracking, documents, billing, claims, exceptions, and audit.
    - Handle missing orders, restricted orders, archived orders, deleted source records, provider gaps, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, section hydration, source navigation, missing order, restricted order, archived order, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

248. [ ] Add LTL quote workflow.
    - Support quote request, quote compare, select, expire, reject, requote, and convert quote to order.
    - Track carrier, service level, transit estimate, accessorials, quote expiration, customer rules, rate visibility, and audit evidence.
    - Add tests for quote creation, comparison, expiration, rejection, requote, quote-to-order conversion, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

249. [ ] Add LTL pickup workflow.
    - Support pickup request, pickup confirmation, dock ready, missed pickup, reschedule, pickup documents, and pickup exception handling.
    - Link pickup workflow to shipper, facility rules, carrier, documents, tracking, notifications, and audit history.
    - Add tests for pickup request, confirmation, missed pickup, reschedule, document linkage, notification routing, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

250. [ ] Add LTL carrier and service selection.
    - Support carrier, service level, transit days, guaranteed service, liftgate, inside delivery, residential, limited access, appointment, and customer/carrier eligibility rules.
    - Prevent selection of disallowed carriers or services based on customer, commodity, lane, equipment, compliance, or facility restrictions.
    - Add tests for service selection, eligibility denial, guaranteed service, accessorial rules, customer rules, carrier rules, and audit events.
    - Record every new or changed route in `apiroutes.md`.

251. [ ] Add LTL freight classification.
    - Capture NMFC, freight class, density, dimensions, weight, pallet count, stackable state, hazmat, temperature, fragile, high-value, and special handling requirements.
    - Validate classification against customer rules, carrier rules, quote rules, documents, and billing readiness.
    - Add tests for classification validation, density calculation, missing NMFC, hazmat handling, reclass risk, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

252. [ ] Add LTL accessorial workflow.
    - Support liftgate, residential, inside pickup, inside delivery, limited access, appointment, sort/seg, detention, reweigh, reclass, redelivery, storage, and notification accessorials.
    - Track requested, approved, rejected, disputed, billed, and customer-visible states with evidence.
    - Add tests for accessorial creation, approval, rejection, dispute, billing handoff, customer visibility, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

253. [ ] Add LTL PRO, BOL, and reference governance.
    - Enforce required PRO, BOL, PO, pickup, delivery, quote, invoice, customer, carrier, and external reference rules by customer and carrier.
    - Detect duplicate references and prevent unsafe order creation or merge confusion.
    - Add tests for required references, duplicate detection, customer-specific validation, carrier-specific validation, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

254. [ ] Add LTL tracking sync.
    - Sync carrier tracking, PRO events, pickup ETA, delivery ETA, terminal events, stale events, delivered-unverified state, and exceptions into the LTL order.
    - Prevent browser-fabricated states and preserve provider/manual evidence for every sync.
    - Add tests for tracking sync, stale events, duplicate events, delivered-unverified handling, provider gaps, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

255. [ ] Add LTL POD and document generation.
    - Generate, preview, store, export, and link BOL, labels, rate confirmation, POD, invoice packet, claim packet, and pickup documents.
    - Ensure generated documents use order data, shipper/consignee data, carrier data, classification, accessorials, and audit references without requiring manual upload first.
    - Add tests for each document type, generation, preview, export, redaction, missing data blockers, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

256. [ ] Add LTL billing readiness.
    - Compare quote vs actual, accessorial approval, reweigh, reclass, dispute state, invoice hold, margin visibility, customer billing state, and carrier pay state.
    - Prevent billing handoff until required POD, documents, accessorial approvals, disputes, and closeout criteria are satisfied.
    - Add tests for billing readiness calculation, invoice hold, accessorial blocker, reweigh/reclass dispute, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

257. [ ] Add LTL claims and OS&D workflow.
    - Support shortage, damage, concealed damage, refusal, lost freight, overage, misdelivery, evidence, deadlines, claim packet, and resolution status.
    - Link claims to documents, photos, POD, carrier, customer, invoice hold, tasks, notifications, and audit history.
    - Add tests for claim creation, evidence package, deadline tracking, claim packet generation, resolution, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

258. [ ] Add LTL exception workflow.
    - Support missed pickup, delayed linehaul, appointment missed, terminal hold, damage, lost freight, address correction, reweigh, reclass, billing hold, and carrier no-response exceptions.
    - Track exception owner, severity, reason, due time, next action, customer visibility, resolution, and audit history.
    - Add tests for exception creation, escalation, resolution, customer visibility, linked task creation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

259. [ ] Add LTL customer visibility contract.
    - Define customer-safe fields for status, tracking, pickup, delivery ETA, documents, claims, exceptions, charges, and accessorials.
    - Hide internal notes, margin, provider payloads, restricted contact data, audit internals, override details, and cross-company data.
    - Add tests for visibility allowlists, denylists, export redaction, notification redaction, portal-ready payloads, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

260. [ ] Add LTL carrier and customer notification routing.
    - Notify carrier, customer team, shipper, consignee, dispatcher, billing, documents, manager, or support on pickup scheduled, missed pickup, in transit, delayed, delivered, POD received, exception, billing hold, and claim events.
    - Respect notification preferences, customer visibility rules, quiet hours where configured, and redaction contracts.
    - Add tests for notification routing, preference suppression, escalation, redaction, retry handling, failed delivery, and audit events.
    - Record every new or changed route in `apiroutes.md`.

261. [ ] Add LTL bulk actions.
    - Support bulk assign owner, request tracking, update status, print labels, print BOL, export, archive, create task, request POD, and send notifications where permitted.
    - Require review of affected, skipped, blocked, stale, restricted, unsafe, and permission-denied records before applying changes.
    - Add tests for bulk preview, partial success, blocked rows, stale rows, idempotency, permissions, exports, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

262. [ ] Add LTL import and replay controls.
    - Support CSV/API import, carrier event replay, quote import, tracking event replay, duplicate event dedupe, rollback, and source lineage.
    - Reject incomplete, unsafe, unsupported, duplicate, or cross-company imported/replayed data with plain-English errors.
    - Add tests for valid import, invalid rows, event replay, duplicate dedupe, rollback, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

263. [ ] Add LTL route failure matrix.
    - Cover list, detail, quote, pickup, tracking, documents, billing, claims, exceptions, bulk, notifications, import, replay, export, and settings routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, server failure, unavailable, provider failure, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

264. [ ] Clean LTL visual contract.
    - Make LTL tabs, filter chips, tables, action bars, inspector, empty states, detail sections, document panels, and exception panels match the production Saber visual contract.
    - Remove raw API labels, weak outlines, giant empty panels, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

265. [ ] Add LTL export controls.
    - Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, and route/audit references.
    - Prevent restricted rates, margin, contacts, customer details, provider payloads, claim internals, and cross-company records from exporting.
    - Add tests for CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

266. [ ] Add LTL accessibility pass.
    - Verify keyboard filters, tabs, tables, detail route, quote workflow, pickup workflow, document generation, claims, modals, exports, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

267. [ ] Add LTL post-deploy smoke.
    - Add deployed-app smoke coverage for loading LTL Orders, filtering views, opening detail, quote workflow, pickup workflow, tracking sync, documents, exports, bulk actions, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

268. [ ] Add LTL rate quote audit trail.
    - Preserve each quoted carrier, rate, service option, accessorial set, expiration, selected/rejected reason, user, timestamp, and source request.
    - Show quote history in the order detail, billing review, customer communication, and audit views where permitted.
    - Add tests for quote audit creation, selection reason, rejection reason, expiration, permission redaction, export behavior, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

269. [ ] Add LTL quote-to-invoice variance handling.
    - Flag when the final carrier invoice differs from the selected quote beyond configured customer, carrier, service, or company tolerance.
    - Route variance to billing hold, dispute, manager review, customer approval, or approved adjustment based on rules.
    - Add tests for tolerance matching, variance detection, billing hold creation, approval workflow, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

270. [ ] Add LTL dimensional weight and density explanation.
    - Show plain-English density, dimensional weight, freight class, and rate-impact calculations using entered dimensions, weight, pallet count, NMFC, and customer/carrier rules.
    - Make explanations available in quote review, order detail, billing dispute, and reclass workflows without exposing restricted pricing internals.
    - Add tests for density calculation, dimensional weight calculation, class explanation, missing data, redaction, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

271. [ ] Add LTL terminal event model.
    - Track pickup terminal, linehaul terminal, destination terminal, out for delivery, terminal hold, transfer, delayed terminal, and terminal exception events.
    - Link terminal events to tracking timeline, ETA, exceptions, customer visibility, and carrier performance.
    - Add tests for terminal event ingestion, duplicate event handling, stale event handling, ETA impact, visibility redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

272. [ ] Add LTL appointment delivery rules.
    - Support appointment-required delivery, consignee scheduling, missed delivery appointment, reschedule, appointment confirmation, and appointment exception states.
    - Apply rules to carrier selection, tracking ETA, customer notifications, exception workflow, and billing/accessorial eligibility.
    - Add tests for appointment requirement, scheduling, missed appointment, reschedule, notification preview, accessorial linkage, and audit events.
    - Record every new or changed route in `apiroutes.md`.

273. [ ] Add LTL consignee contact governance.
    - Define who can view, edit, mask, export, and print consignee contact details on BOLs, labels, pickup documents, notifications, and customer-facing views.
    - Preserve contact edit history and prevent unauthorized exposure of private contact data.
    - Add tests for view permissions, edit permissions, masking, document generation, export redaction, notification redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

274. [ ] Add LTL multi-piece shipment handling.
    - Support piece-level count, dimensions, weight, labels, status, terminal events, partial delivery, partial shortage, partial damage, and piece-level POD evidence.
    - Roll piece-level status into order status without losing partial exception details.
    - Add tests for piece creation, label generation, partial delivery, partial shortage, partial damage, status rollup, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

275. [ ] Add LTL reweigh and reclass dispute packet.
    - Generate evidence packets with original class, revised class, original weight, revised weight, dimensions, density, photos, carrier notice, operator notes, and audit references.
    - Link packets to billing hold, customer approval, carrier dispute, claim workflow, and documents.
    - Add tests for packet generation, required evidence, redaction, dispute linkage, export, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

276. [ ] Add LTL carrier pickup confirmation idempotency.
    - Prevent duplicate pickup confirmations from carrier event replay, provider retry, CSV/API import, browser retry, or manual double-submit.
    - Preserve duplicate evidence without creating duplicate tracking events, notifications, tasks, or audit outcomes.
    - Add tests for duplicate provider confirmation, duplicate import confirmation, duplicate manual confirmation, idempotency keys, stale pickup, and audit evidence.
    - Record every new or changed route in `apiroutes.md`.

277. [ ] Add LTL data quality dashboard.
    - Surface missing PRO, missing BOL, impossible weight/class, missing consignee, missing carrier, stale terminal event, missing POD, quote/invoice variance, duplicate reference, and orphaned tracking events.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

278. [ ] Add LTL customer tariff and profile rules.
    - Support customer-specific allowed carriers, excluded carriers, accessorial rules, markup, minimum charge, service exclusions, quote tolerance, document requirements, and billing rules.
    - Enforce profile rules in quote, order create, carrier selection, documents, billing readiness, exports, and customer-visible responses.
    - Add tests for profile matching, fallback rules, blocked carrier, markup/minimum application, service exclusion, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

279. [ ] Add LTL closeout checklist.
    - Require delivered status, POD received, claim cleared or approved, accessorials resolved, invoice variance cleared, documents complete, tracking closed, and audit complete before closeout.
    - Allow manager override only with reason, evidence, permission, and audit history.
    - Add tests for closeout-ready calculation, missing POD blocker, open claim blocker, invoice variance blocker, manager override, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

280. [ ] Add final LTL production acceptance gate.
    - Require route documentation, permission tests, smoke coverage, export verification, document generation, billing readiness, tracking sync, claims, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

281. [ ] Add EDI/Tenders v1 production surface.
    - Build route-backed views for Incoming, Pending Review, Accepted, Rejected, Response Issues, Failed, and Archived.
    - Ensure every view is company-scoped, partner-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, partner isolation, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

282. [ ] Add EDI/Tenders detail route.
    - Add a reload-safe tender detail route with customer, partner, lane, stops, equipment, rates, references, deadlines, raw/sanitized message, generated load link, response state, and audit.
    - Handle missing tenders, restricted tenders, archived tenders, partner mismatch, parser gaps, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, section hydration, generated load link, missing tender, restricted tender, partner isolation, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

283. [ ] Add EDI/Tenders lifecycle.
    - Support received, parsed, pending review, accepted, rejected, expired, failed, reprocessed, load-created, archived, and held states with validated transitions.
    - Record actor, company, partner, message type, source message, reason, timestamp, idempotency key, and audit event for each mutation.
    - Add tests for lifecycle transitions, invalid transitions, stale state, duplicate response, parser failure, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

284. [ ] Add 204 tender intake.
    - Parse and validate tender load data, stops, contacts, references, equipment, commodity, rates, dates, appointment windows, and customer/partner rules.
    - Reject incomplete, unsafe, duplicate, malformed, or cross-company tender data with plain-English errors and preserved evidence.
    - Add tests for valid 204 intake, missing required data, malformed segments, duplicate tender, bad dates, partner mismatch, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

285. [ ] Add 990 response workflow.
    - Support accept and reject responses with reason, deadline, partner rule, outbound message status, idempotency, and audit history.
    - Prevent duplicate, late, unauthorized, stale, or partner-invalid responses.
    - Add tests for accept, reject, late response, duplicate response, outbound failure, retry, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

286. [ ] Add 997 functional acknowledgment tracking.
    - Track accepted, partially accepted, rejected, missing, late, duplicate, and mismatched acknowledgments for inbound and outbound EDI messages.
    - Link acknowledgment state to tender detail, partner health, transport monitoring, tasks, and audit history.
    - Add tests for accepted 997, rejected 997, missing acknowledgment, late acknowledgment, duplicate acknowledgment, control mismatch, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

287. [ ] Add 824 application advice handling.
    - Capture partner-side rejection, validation issues, missing data, business-rule failures, and post-response issues from 824 application advice.
    - Route issues to pending review, response issue queue, tasks, partner diagnostics, and audit timeline.
    - Add tests for 824 intake, issue classification, linked tender update, task creation, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

288. [ ] Add EDI/Tenders partner contract profiles.
    - Support customer/partner-specific rules for required segments, accepted equipment codes, deadline windows, reject reasons, reference rules, mapping versions, and response requirements.
    - Enforce profiles during intake, review, accept, reject, reprocess, export, and generated load creation.
    - Add tests for profile matching, fallback rules, required segment enforcement, equipment code validation, deadline enforcement, permissions, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

289. [ ] Add EDI/Tenders control number reconciliation.
    - Track ISA, GS, ST, interchange, group, transaction, partner, sequence, duplicate, missing, replay, and mismatch states.
    - Prevent unsafe processing of duplicate or out-of-sequence messages unless explicitly reprocessed with approval.
    - Add tests for duplicate control number, missing sequence, replay protection, mismatch detection, approved reprocess, partner isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

290. [ ] Add EDI/Tenders mapping version history.
    - Version mappings by partner, customer, message type, effective date, status, owner, test evidence, and rollback reference.
    - Preserve mapping version used for each parsed message and allow manager-approved rollback.
    - Add tests for mapping version selection, effective date handling, rollback, retired mapping denial, parser compatibility, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

291. [ ] Add tender-to-load conversion.
    - Convert accepted tenders into loads with source message evidence, customer rules, stops, references, equipment, rate data, documents, tracking readiness, and audit.
    - Prevent duplicate loads from duplicate tenders, duplicate responses, replayed messages, or browser retries.
    - Add tests for conversion, duplicate prevention, source evidence, missing data blockers, idempotency, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

292. [ ] Add EDI/Tenders expiration rules.
    - Auto-expire tenders by partner deadline, pickup window, customer rule, missing response, expired quote, or manager hold.
    - Show expiration timing and reason in list, detail, Dashboard, Command Center, Search, notifications, exports, and audit.
    - Add tests for expiration calculation, timezone handling, partner deadlines, customer rules, response blockers, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

293. [ ] Add EDI/Tenders reprocessing approval flow.
    - Require manager approval to reprocess production messages with reason, source payload, mapping version, before/after diff, expected outcome, and audit history.
    - Prevent unsafe reprocessing that would duplicate loads, duplicate responses, hide failures, or mutate archived evidence.
    - Add tests for approval request, approve, reject, reprocess after approval, blocked reprocess, diff capture, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

294. [ ] Add EDI/Tenders sandbox certification mode.
    - Support partner certification and test messages without creating production loads, production analytics, customer-visible notifications, or billing records.
    - Keep sandbox data clearly labeled, permissioned, isolated, purgeable, and excluded from production metrics.
    - Add tests for sandbox intake, sandbox accept/reject, production isolation, purge, permissions, and no production side effects.
    - Record every new or changed route in `apiroutes.md`.

295. [ ] Add EDI/Tenders message type separation.
    - Keep 204, 990, 997, 824, 214, invoice, and other EDI workflows separated by route, permission, parser, queue, diagnostics, and audit.
    - Prevent message-type confusion from routing a status update as a tender, a tender as an acknowledgment, or a test message as production.
    - Add tests for message type routing, wrong-type rejection, permission separation, parser separation, queue counts, and audit events.
    - Record every new or changed route in `apiroutes.md`.

296. [ ] Add EDI/Tenders transport monitoring.
    - Monitor SFTP, API, email, webhook, polling, outbound queue, retry queue, failed delivery, partner downtime, and credential health.
    - Show degraded state and safe retry guidance without exposing credentials or raw payloads to ordinary operators.
    - Add tests for transport health, failed inbound, failed outbound, retry behavior, credential redaction, provider outage, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

297. [ ] Add EDI/Tenders parser fuzz and negative tests.
    - Test malformed segments, missing required data, duplicate references, bad dates, bad control numbers, unsupported codes, oversize messages, and unexpected loops.
    - Ensure parser failures are safe, redacted, auditable, and never create partial unsafe loads.
    - Add tests for each malformed case, parser timeout, safe rejection, preserved evidence, redaction, and no accidental 500 responses.
    - Record every new or changed route in `apiroutes.md`.

298. [ ] Add EDI/Tenders redaction and raw message access.
    - Show normal users plain-English message summaries while restricting sanitized and raw payload access to permitted diagnostics users.
    - Redact credentials, contact data, rates where restricted, internal notes, partner secrets, and cross-company data from ordinary UI and exports.
    - Add tests for summary view, sanitized payload view, raw payload view, permission denial, export redaction, and audit access logging.
    - Record every new or changed route in `apiroutes.md`.

299. [ ] Clean EDI/Tenders operator language.
    - Replace raw segment names, enum labels, route names, `/api` text, SQL-like labels, and computer-speak with plain-English operator language outside diagnostics.
    - Keep technical segment details available only behind permissioned diagnostics and audit views.
    - Add tests or visual checks for visible copy in cards, tabs, tables, inspector, empty states, errors, exports, and action bars.
    - Record every new or changed route in `apiroutes.md`.

300. [ ] Add EDI/Tenders bulk actions.
    - Support bulk accept, reject, assign owner, reprocess request, archive, export, create task, retry outbound, and mark reviewed where permitted.
    - Require review of affected, skipped, blocked, stale, duplicate, expired, restricted, unsafe, and permission-denied records before applying changes.
    - Add tests for bulk preview, partial success, blocked rows, duplicate rows, expired rows, idempotency, permissions, and audit logging.
    - Record every new or changed route in `apiroutes.md`.

301. [ ] Add EDI/Tenders route failure matrix.
    - Cover list, detail, intake, accept, reject, reprocess, acknowledgment, application advice, partner profiles, mapping versions, transport, diagnostics, bulk, export, and sandbox routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, parser failure, transport failure, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

302. [ ] Add EDI/Tenders export controls.
    - Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, partner, visible columns, redaction, and route/audit references.
    - Prevent raw payloads, partner secrets, credentials, restricted rates, contacts, customer details, and cross-company records from exporting.
    - Add tests for CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

303. [ ] Clean EDI/Tenders visual contract.
    - Make EDI/Tenders tabs, buttons, tables, filters, inspector, empty states, diagnostics, detail sections, and action bars match the production Saber visual contract.
    - Remove raw API labels, weak outlines, giant empty panels, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

304. [ ] Add EDI/Tenders accessibility pass.
    - Verify keyboard tabs, filters, tables, detail route, accept/reject modals, reprocess approval, diagnostics, exports, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

305. [ ] Add EDI/Tenders post-deploy smoke.
    - Add deployed-app smoke coverage for loading EDI/Tenders, filtering views, opening detail, accept/reject, failed route, reprocess guard, acknowledgment display, exports, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

306. [ ] Add final EDI/Tenders production acceptance gate.
    - Require route documentation, permission tests, partner profiles, mapping evidence, parser negative tests, smoke coverage, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

307. [ ] Add EDI/Tenders duplicate tender business rules.
    - Distinguish duplicate tender ID, same load data, revised tender, canceled tender, replayed tender, and partner resend behavior.
    - Block unsafe duplicates while allowing valid revisions, cancellations, and approved reprocessing.
    - Add tests for duplicate tender ID, duplicate load data, valid revision, valid cancellation, replay protection, partner resend handling, and audit events.
    - Record every new or changed route in `apiroutes.md`.

308. [ ] Add EDI/Tenders tender revision workflow.
    - Support revised 204 updates before acceptance, after acceptance, and after load creation with changed rate, stops, equipment, references, dates, and customer rules.
    - Require review, diff display, downstream load impact, response impact, and audit history before applying risky revisions.
    - Add tests for pre-accept revision, post-accept revision, post-load revision, diff rendering, blocked revision, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

309. [ ] Add EDI/Tenders cancellation workflow.
    - Support partner tender cancellation before acceptance, after acceptance, and after load creation with safe downstream load, task, document, notification, and audit handling.
    - Prevent unsafe cancellation when dispatch, carrier assignment, billing, or customer rules require manager review.
    - Add tests for pre-accept cancellation, post-accept cancellation, post-load cancellation, blocked cancellation, notification routing, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

310. [ ] Add EDI/Tenders reject reason governance.
    - Maintain standardized reject reasons by partner, customer, tender type, deadline state, equipment, lane, rate, capacity, compliance, and business rule.
    - Enforce allowed reject reasons in UI, API, bulk actions, outbound 990 responses, exports, analytics, and audit.
    - Add tests for reason configuration, valid reason, invalid reason, partner-specific reason, bulk reject reason, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

311. [ ] Add EDI/Tenders deadline SLA timers.
    - Show visible tender response countdowns, due-soon warnings, overdue state, business-hours rules, partner deadlines, customer rules, and escalation before expiration.
    - Keep timers consistent across EDI/Tenders, Dashboard, Command Center, Search, Tasks, notifications, and exports.
    - Add tests for SLA calculation, timezone handling, business-hours rules, due-soon state, expiration, escalation, and tenant isolation.
    - Record every new or changed route in `apiroutes.md`.

312. [ ] Add EDI/Tenders outbound queue retry policy.
    - Define retry schedule, max attempts, retryable errors, non-retryable errors, poison queue, manual retry approval, and failed outbound escalation.
    - Show safe retry guidance without leaking credentials, raw payloads, or partner secrets.
    - Add tests for retry schedule, max attempts, poison queue, manual retry approval, non-retryable failure, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

313. [ ] Add EDI/Tenders partner credential rotation evidence.
    - Track SFTP/API/email/webhook credentials by partner with owner, last rotated, expiration, status, evidence, and audit history without exposing secret values.
    - Alert before expiration and block unsafe partner operations when credentials are expired or revoked.
    - Add tests for credential metadata, rotation evidence, expiration alert, expired credential behavior, secret redaction, permissions, and audit access logging.
    - Record every new or changed route in `apiroutes.md`.

314. [ ] Add EDI/Tenders data quality dashboard.
    - Surface missing references, bad mapping, stuck outbound, late acknowledgment, duplicate control numbers, missing partner profile, parser failures, expired tenders, and orphaned generated loads.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

315. [ ] Add EDI/Tenders partner health score.
    - Track acceptance rate, rejection rate, late acknowledgments, failed transmissions, mapping failures, reprocessing frequency, duplicate messages, SLA misses, and transport uptime.
    - Aggregate health without exposing restricted payloads, partner secrets, customer data, or cross-company data.
    - Add tests for health calculation, filters, redaction, tenant isolation, empty health state, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

316. [ ] Add EDI/Tenders customer-specific acceptance rules.
    - Support customer rules for auto-review, manual review, lane acceptance, equipment acceptance, rate tolerance, required references, blocked carriers, deadlines, and required documents.
    - Enforce rules during intake, review, accept, reject, conversion, revision, cancellation, exports, and customer-visible responses.
    - Add tests for rule matching, fallback rules, auto-review, manual review, blocked acceptance, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

317. [ ] Add EDI/Tenders financial variance review.
    - Compare accepted tender rate, generated load rate, carrier cost, customer billing rate, accessorials, and billed rate where permitted.
    - Flag variance beyond configured tolerance and route to manager review, billing hold, customer approval, or corrected load data.
    - Add tests for variance detection, tolerance matching, billing hold, manager review, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

318. [ ] Add EDI/Tenders incident mode.
    - Allow partner-scoped or system-scoped pause of intake, parsing, outbound responses, auto-conversion, retries, and reprocessing during bad mappings, bad credentials, bad transport, or partner incidents.
    - Show operators what is paused and why while preserving safe read-only access and manual review.
    - Add tests for incident mode enable, disable, scoped pause, suppressed automation, safe manual actions, permissions, observability, and audit events.
    - Record every new or changed route in `apiroutes.md`.

319. [ ] Add EDI/Tenders customer-safe notification preview.
    - Preview outbound customer-facing tender updates, accept/reject summaries, delay notices, cancellation notices, and issue notifications before sending where configured.
    - Show exactly what the customer will see and redact raw segments, provider payloads, partner secrets, internal notes, margin, private contacts, and audit internals.
    - Add tests for preview rendering, approval/send workflow, redaction, notification suppression, failed delivery, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

320. [ ] Add Documents v1 production surface.
    - Build route-backed views for Inbox, Needs Review, Missing, Expiring, Rejected, Approved, Billing Ready, Compliance Ready, Claims, and Archived.
    - Ensure every view is company-scoped, source-record scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

321. [ ] Add Documents detail route.
    - Add a reload-safe document detail route with preview, metadata, linked records, versions, notes, tags, classification, matching state, storage state, permissions, and audit.
    - Handle missing documents, restricted documents, archived documents, unsafe documents, deleted source records, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, preview hydration, linked records, missing document, restricted document, unsafe document, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

322. [ ] Add Documents storage contract.
    - Store immutable originals, safe derived files, checksum, content type, file size, storage key, retention state, restore state, and audit evidence.
    - Prevent mutation or deletion of originals outside approved retention, purge, or legal-hold workflows.
    - Add tests for immutable original storage, checksum validation, derived file creation, size limits, content type validation, restore, retention, and audit events.
    - Record every new or changed route in `apiroutes.md`.

323. [ ] Add Documents upload intake.
    - Validate uploads with file type, size, checksum, duplicate detection, unsafe or virus scan state, source record, uploader, and external source capture.
    - Keep unsafe, rejected, duplicate, and pending-scan documents visible only through safe states.
    - Add tests for valid upload, invalid type, oversize file, duplicate file, unsafe scan, external source capture, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

324. [ ] Add Documents generated document workflow.
    - Generate BOL, labels, rate confirmation, invoice packet, POD checklist, claim packet, compliance packet, pickup documents, and customer-required documents from source data.
    - Store generated documents with template, version, actor, timestamp, source data snapshot, export/download route, and audit evidence.
    - Add tests for each generated type, missing data blockers, source snapshot, versioning, redaction, download/export, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

325. [ ] Add Documents classification.
    - Support automatic and manual classification for BOL, POD, rate confirmation, invoice, W9, insurance, authority, claim evidence, compliance document, label, photo evidence, and other configured types.
    - Track classifier, confidence, review state, override reason, source record, and audit history.
    - Add tests for auto classification, manual classification, low confidence, override reason, invalid class, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

326. [ ] Add Documents OCR and text extraction.
    - Extract text with confidence, page references, searchable fields, retry state, failure state, redaction state, and extraction audit.
    - Index extracted text only where permissions and redaction rules allow it.
    - Add tests for extraction success, extraction failure, retry, confidence display, search indexing, redaction, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

327. [ ] Add Documents matching.
    - Match documents to loads, LTL orders, carriers, customers, shippers, locations, claims, invoices, tasks, and EDI/Tenders where permitted.
    - Use references, extracted text, source metadata, uploaded context, sender, document type, and date ranges to propose matches.
    - Add tests for matching to each source type, no-match state, multi-match state, permission redaction, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

328. [ ] Add Documents matching confidence and conflict resolution.
    - Show match confidence and require manual resolution when a document could match multiple records or conflicts with existing document state.
    - Preserve rejected matches, selected match, reason, reviewer, timestamp, and audit evidence.
    - Add tests for high-confidence auto-match, low-confidence review, conflict resolution, rejected match, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

329. [ ] Add Documents versioning.
    - Support revisions, corrected copies, voided versions, superseded versions, generated-source snapshots, version notes, and restore behavior.
    - Preserve immutable original evidence while making the active version clear to operators.
    - Add tests for new version, corrected version, voided version, superseded version, restore, active version display, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

330. [ ] Add Documents annotations and notes.
    - Support internal notes, review notes, pinned issues, field-level comments, page annotations, resolution notes, and redaction-safe comment visibility.
    - Keep notes separated by internal, customer-visible, carrier-visible, billing, compliance, and claims visibility where configured.
    - Add tests for note creation, annotation creation, pinned issues, visibility redaction, edit history, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

331. [ ] Add Documents request workflow.
    - Request POD, rate confirmation, invoice, claim evidence, compliance documents, customer documents, carrier documents, and internal review from the correct party.
    - Track requested party, channel, due time, template, linked source record, reminder state, received state, and audit history.
    - Add tests for request creation, required fields, recipient permissions, source linkage, received state, cancellation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

332. [ ] Add Documents request reminders.
    - Support reminder schedules, escalation, owner assignment, failed reminder state, notification audit, quiet hours where configured, and suppression rules.
    - Prevent duplicate reminder noise and preserve failed delivery evidence.
    - Add tests for reminder schedule, escalation, suppression, failed reminder, retry behavior, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

333. [ ] Add Documents packages.
    - Build billing packet, claims packet, carrier packet, customer packet, compliance packet, load packet, and LTL packet workflows.
    - Track packet requirements, missing items, generated documents, uploaded documents, approval state, export state, and audit evidence.
    - Add tests for packet creation, missing items, approval, export, redaction, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

334. [ ] Add Documents billing handoff.
    - Route billing-ready document packets with missing document blockers, invoice hold, approval state, accessorial evidence, rate confirmation, POD, and audit references.
    - Prevent billing handoff until required documents and approvals are complete.
    - Add tests for billing packet readiness, missing document blocker, invoice hold, approval, handoff, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

335. [ ] Add Documents compliance handoff.
    - Support authority, insurance, W9, carrier compliance, customer compliance, location compliance, asset compliance, expiration alerts, and renewal evidence.
    - Link compliance documents to carriers, customers, locations, assets, loads, tasks, and audit history.
    - Add tests for compliance document linkage, expiration alert, renewal, blocked compliance, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

336. [ ] Add Documents claims packet readiness.
    - Build claims packets with OS&D photos, POD, BOL, inspection notes, carrier notices, customer evidence, deadlines, claim form, and audit references.
    - Block claim submission until required evidence is present or a manager override is approved.
    - Add tests for packet readiness, missing evidence blocker, deadline tracking, manager override, export, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

337. [ ] Add Documents photo evidence.
    - Support upload and capture of photos with metadata, source record, timestamp, optional location handling, redaction state, classification, and claim/accessorial linkage.
    - Prevent unauthorized exposure of location, private contacts, restricted customer data, or unsafe images.
    - Add tests for photo upload, metadata capture, location redaction, claim linkage, accessorial linkage, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

338. [ ] Add Documents split, merge, and page operations.
    - Support split PDFs, merge documents, rotate pages, reorder pages, remove pages, extract pages, and preserve immutable originals.
    - Require reason and audit history for destructive-looking page operations.
    - Add tests for split, merge, rotate, reorder, remove, extract, original preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

339. [ ] Add Documents external share and portal publication.
    - Support permissioned customer and carrier sharing with expiration, revocation, recipient scope, watermarking where configured, download limits, and audit evidence.
    - Prevent sharing restricted documents, unsafe documents, internal-only notes, margin, private contacts, provider payloads, and cross-company data.
    - Add tests for share creation, revocation, expiration, download, watermarking, permission denial, redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

340. [ ] Add Documents email ingestion.
    - Support inbound document mailbox, attachment extraction, sender trust, spam/unsafe handling, source matching, duplicate detection, and ingestion audit.
    - Keep untrusted or unsafe inbound documents in safe review states.
    - Add tests for trusted sender, untrusted sender, attachment extraction, spam handling, unsafe attachment, source matching, duplicate detection, and audit events.
    - Record every new or changed route in `apiroutes.md`.

341. [ ] Add Documents webhook and subscription events.
    - Publish events for document created, uploaded, generated, classified, matched, approved, rejected, expired, published, requested, received, versioned, and archived.
    - Make events idempotent, tenant-scoped, redacted, correlated, retryable, and safe for downstream workflows.
    - Add tests for event payloads, idempotency, redaction, retry behavior, tenant isolation, and failure handling.
    - Record every new or changed route in `apiroutes.md`.

342. [ ] Add Documents retention, legal hold, purge, and restore.
    - Support archive, purge, restore, retention schedules, legal hold blockers, evidence preservation, purge approvals, and audit history.
    - Block destructive actions when legal hold, claim, billing retention, compliance retention, or customer policy requires preservation.
    - Add tests for retention, archive, restore, purge approval, legal hold denial, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

343. [ ] Add Documents route failure matrix.
    - Cover list, detail, upload, download, preview, generate, classify, match, resolve, annotate, request, package, share, import, export, archive, purge, and restore routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, unsafe file, scan pending, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

344. [ ] Add Documents export and download controls.
    - Support secure download, CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, watermarking where configured, filename rules, and route/audit references.
    - Prevent restricted documents, unsafe documents, private contacts, margin, provider payloads, internal notes, and cross-company records from exporting or downloading.
    - Add tests for secure download, CSV export, Excel export, PDF export, filename rules, watermarking, redaction, permissions, empty exports, and export audit.
    - Record every new or changed route in `apiroutes.md`.

345. [ ] Clean Documents visual contract.
    - Make Documents views, preview panel, upload area, detail sections, package panels, request panels, matching panels, and action bars match the production Saber visual contract.
    - Remove raw API labels, weak outlines, giant empty boxes, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, preview density, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

346. [ ] Add Documents accessibility pass.
    - Verify keyboard preview, page controls, upload, annotations, matching, requests, packages, modals, exports, download controls, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

347. [ ] Add Documents post-deploy smoke.
    - Add deployed-app smoke coverage for loading Documents, filtering views, opening detail, preview, upload, generate, download, request, package, matching, export, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

348. [ ] Add final Documents production acceptance gate.
    - Require route documentation, permission tests, storage evidence, scan states, retention/legal hold behavior, generated documents, package readiness, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

349. [ ] Add Documents template governance link.
    - Require every generated document to store the template id, template version, template approval state, source data snapshot, generation actor, and generation timestamp.
    - Show template lineage in detail, package, export, audit, and dispute views where permitted.
    - Add tests for template lineage capture, version capture, unapproved template blocking, source snapshot, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

350. [ ] Add Documents stale-source detection.
    - Detect when the linked load, LTL order, carrier, customer, shipper, location, claim, invoice, or source record changes after document generation or approval.
    - Mark affected documents as needs review, needs regeneration, stale, or superseded based on document type and business rules.
    - Add tests for source change detection, stale state, regeneration prompt, supersede behavior, permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

351. [ ] Add Documents correction approval workflow.
    - Require manager-approved corrections for metadata, match, classification, generated output, visibility, packet inclusion, and source linkage when risk rules require it.
    - Capture reason, before/after values, evidence, reviewer, timestamp, downstream impact, and audit history.
    - Add tests for correction request, approval, rejection, required reason, downstream update, permission denial, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

352. [ ] Add Documents chain of custody.
    - Record who uploaded, generated, viewed, downloaded, shared, approved, rejected, classified, matched, corrected, archived, restored, purged, or exported each document and when.
    - Make custody records searchable and exportable only where permitted.
    - Add tests for custody event creation, view/download/share tracking, export tracking, permission redaction, tenant isolation, and audit immutability.
    - Record every new or changed route in `apiroutes.md`.

353. [ ] Add Documents customer and carrier visibility preview.
    - Preview exactly what customer-facing or carrier-facing users will see before publish, share, notification, or package export.
    - Highlight hidden fields, redacted pages, omitted notes, restricted documents, watermarking, expiration, and recipient scope.
    - Add tests for preview rendering, customer redaction, carrier redaction, restricted document blocking, share approval, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

354. [ ] Add Documents malware quarantine workflow.
    - Support quarantine, safe release, rejection, deletion request, scan retry, uploader notification, and security audit for unsafe or suspicious files.
    - Prevent preview, download, export, share, OCR, package inclusion, or matching while quarantined unless explicitly permitted for security review.
    - Add tests for quarantine state, release, rejection, scan retry, blocked actions, security permissions, notifications, and audit events.
    - Record every new or changed route in `apiroutes.md`.

355. [ ] Add Documents duplicate resolution workflow.
    - Support merge, link, supersede, reject, keep separate, and mark duplicate with reason, evidence, and audit history.
    - Preserve original files, versions, matches, notes, package references, and custody events during duplicate resolution.
    - Add tests for duplicate detection, merge, link, supersede, reject, original preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

356. [ ] Add Documents expiration renewal workflow.
    - Support renewal owner, reminder schedule, replacement upload, approval, rejection, grace period, expired state, and compliance impact for insurance, authority, W9, licenses, contracts, and other expiring documents.
    - Link renewal state to carriers, customers, locations, assets, compliance holds, tasks, and notifications.
    - Add tests for renewal reminders, replacement upload, approval, rejection, expired state, compliance hold linkage, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

357. [ ] Add Documents packet PDF assembly rules.
    - Define packet ordering, cover page, table of contents, bookmarks, page numbers, watermarks, redaction, included document types, and missing-document placeholders.
    - Apply rules to billing packets, claims packets, compliance packets, customer packets, carrier packets, load packets, and LTL packets.
    - Add tests for packet order, cover page, bookmarks, watermarking, redaction, missing placeholders, export, and permissions.
    - Record every new or changed route in `apiroutes.md`.

358. [ ] Add Documents signed URL and session expiry policy.
    - Define temporary download/share link expiry, revocation, recipient scope, maximum downloads, audit tracking, and expired-link behavior when signed URLs are used.
    - Prevent reuse after revocation, expiration, permission changes, legal hold changes, quarantine, or record ownership changes.
    - Add tests for signed URL creation, expiry, revocation, permission change invalidation, download limit, audit tracking, and denied access.
    - Record every new or changed route in `apiroutes.md`.

359. [ ] Add Documents data quality dashboard.
    - Surface missing source, missing type, low OCR confidence, unmatched documents, duplicate documents, expired documents, failed scans, stale generated documents, missing package requirements, and broken external shares.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

360. [ ] Add Documents production acceptance gate by document type.
    - Define acceptance criteria for BOL, POD, rate confirmation, invoice packet, claim packet, compliance packet, carrier packet, customer packet, and LTL packet.
    - Require route documentation, generation/upload evidence, preview, redaction, export/download, package inclusion, permissions, retention, and smoke evidence per document type.
    - Add tests for each document-type gate, missing evidence, stale evidence, permission failure, route documentation mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

361. [ ] Add Doc Templates v1 production surface.
    - Build route-backed views for Active, Draft, Needs Review, Approved, Rejected, Disabled, and Archived templates.
    - Ensure every view is company-scoped, template-type scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.
    - Add tests for view counts, filters, empty states, permissions, tenant isolation, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

362. [ ] Add Doc Templates detail route.
    - Add a reload-safe template detail route with preview, fields, variables, version history, approval state, usage, scope, linked generated documents, and audit.
    - Handle missing templates, restricted templates, disabled templates, archived templates, invalid versions, and permission denial with plain-English states.
    - Add tests for direct URL load, reload, preview hydration, version history, generated document links, missing template, restricted template, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

363. [ ] Add Doc Templates structured editor.
    - Build a structured editor for document sections, fields, variables, tables, terms, signatures, page layout, headers, footers, and conditional blocks.
    - Prevent unsupported markup, unsafe variables, broken conditions, and layout-breaking edits from being saved or published.
    - Add tests for section editing, variable insertion, table editing, signature blocks, invalid markup, broken conditions, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

364. [ ] Add Doc Templates variable registry.
    - Define allowed variables, source modules, data types, required or optional state, formatting rules, fallback behavior, redaction state, and display labels.
    - Prevent use of unknown, restricted, deprecated, or cross-company variables.
    - Add tests for valid variables, invalid variables, formatting, fallbacks, restricted variables, deprecated variables, permissions, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

365. [ ] Add Doc Templates data-source contracts.
    - Define data contracts for Loads, LTL Orders, Customers, Carriers, Shippers, Locations, Documents, Claims, Billing, Assets, and EDI/Tenders.
    - Validate required data before preview, publish, and document generation.
    - Add tests for each source contract, missing data blockers, type mismatches, redaction, tenant isolation, and generated document compatibility.
    - Record every new or changed route in `apiroutes.md`.

366. [ ] Add Doc Templates versioning.
    - Support draft, approved version, active version, superseded version, disabled version, archived version, rollback, version notes, and source diff.
    - Preserve version evidence on every generated document and block silent changes to active templates.
    - Add tests for new draft, approval version, activation, supersede, rollback, disabled version blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

367. [ ] Add Doc Templates approval workflow.
    - Support reviewer assignment, approval, rejection, requested changes, publish gate, change reason, effective date, and audit history.
    - Prevent unapproved templates from generating production documents unless a permitted sandbox/test render mode is used.
    - Add tests for approval request, approve, reject, requested changes, publish gate, unapproved template blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

368. [ ] Add Doc Templates test render.
    - Render previews using safe sample data or selected permitted source records without creating production documents.
    - Show missing variables, redacted values, page overflow, conditional sections, and layout warnings before publish.
    - Add tests for sample render, source-record render, missing variables, redaction, page overflow, layout warnings, permissions, and no production side effects.
    - Record every new or changed route in `apiroutes.md`.

369. [ ] Add Doc Templates validation.
    - Validate missing variables, invalid sections, unsupported fields, broken conditions, page overflow, invalid signatures, unsupported tables, and incompatible source contracts.
    - Block publish when validation errors remain and show plain-English fix guidance.
    - Add tests for each validation error, warning-only state, publish blocking, fix guidance, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

370. [ ] Add Doc Templates permissions.
    - Separate permissions for view, create, edit, approve, publish, disable, archive, use, test render, import, export, rollback, and view usage analytics.
    - Enforce permissions consistently across UI controls, routes, generation flows, imports, exports, and audits.
    - Add tests for each permission, hidden actions, denied routes, cross-company isolation, export redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

371. [ ] Add customer and carrier scoped Doc Templates.
    - Scope templates by customer, carrier, equipment, service type, commodity, document type, lane, compliance profile, and effective date.
    - Prevent incompatible or restricted templates from being selected during generation.
    - Add tests for customer scope, carrier scope, equipment scope, commodity scope, effective date, incompatible template blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

372. [ ] Add Doc Templates selection rules.
    - Automatically select the correct BOL, rate confirmation, label, invoice packet, claim packet, compliance packet, customer packet, carrier packet, and LTL packet template.
    - Explain selection reason and allow permitted override with reason and audit history.
    - Add tests for automatic selection, fallback selection, override, blocked override, missing template, permissions, and generated document lineage.
    - Record every new or changed route in `apiroutes.md`.

373. [ ] Add generated-document lineage for Doc Templates.
    - Ensure every generated document stores template id, template version, selected rule, source data snapshot, render actor, render timestamp, and render warnings.
    - Make lineage visible in generated document detail, package detail, exports, audit, and disputes where permitted.
    - Add tests for lineage capture, selected rule capture, source snapshot, render warnings, permission redaction, and audit events.
    - Record every new or changed route in `apiroutes.md`.

374. [ ] Add Doc Templates rollback impact review.
    - Show documents, active generation flows, customers, carriers, packets, and scheduled jobs affected by template rollback, disable, archive, or activation changes.
    - Require confirmation and reason for risky template changes.
    - Add tests for impact calculation, rollback review, disable review, archive review, confirmation, permission denial, and audit events.
    - Record every new or changed route in `apiroutes.md`.

375. [ ] Add Doc Templates usage analytics.
    - Track usage count, generated document count, failures, stale templates, most-used templates, render errors, validation errors, override frequency, and approval cycle time.
    - Aggregate analytics without exposing restricted document content, customer data, carrier data, or cross-company data.
    - Add tests for analytics calculation, filters, empty analytics, redaction, tenant isolation, and export behavior.
    - Record every new or changed route in `apiroutes.md`.

376. [ ] Add Doc Templates import and export.
    - Support safe template import and export with validation, version preservation, scope preservation, variable validation, no secrets, and rollback evidence.
    - Reject incompatible, unsafe, duplicate, unsupported, or cross-company imports with plain-English errors.
    - Add tests for valid import, invalid import, duplicate import, export, version preservation, secret rejection, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

377. [ ] Add Doc Templates duplicate detection.
    - Detect duplicate names, same document type and scope, conflicting active templates, duplicate variables, and conflicting selection rules.
    - Allow permitted merge, rename, disable, or keep separate decisions with reason and audit history.
    - Add tests for duplicate detection, conflict detection, merge, rename, disable, keep separate, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

378. [ ] Add Doc Templates legal and brand compliance.
    - Enforce approved logos, legal terms, required footer blocks, disclaimers, signature clauses, customer-specific legal language, and brand-safe formatting.
    - Block publish when required legal or brand blocks are missing or outdated.
    - Add tests for logo enforcement, legal terms enforcement, footer enforcement, customer legal language, publish blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

379. [ ] Add Doc Templates localization and timezone formatting.
    - Support date, time, currency, unit, address, timezone, phone, and locale formatting by company, customer, shipment, and document type.
    - Prevent ambiguous appointment windows, wrong timezone display, wrong currency, and incorrect unit conversion.
    - Add tests for date formatting, timezone formatting, currency formatting, unit conversion, address formatting, locale fallback, and generated document output.
    - Record every new or changed route in `apiroutes.md`.

380. [ ] Add Doc Templates route failure matrix.
    - Cover list, detail, create, edit, validate, preview, test render, approve, publish, disable, archive, rollback, import, export, usage analytics, and selection routes.
    - Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, render failure, server failure, unavailable, and stale-source states.
    - Add tests for route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

381. [ ] Clean Doc Templates visual contract.
    - Make the template list, editor, preview panel, validation panel, version history, approval workflow, usage panel, and action bars match the production Saber visual contract.
    - Remove raw API labels, raw variable noise in normal UI, weak outlines, giant empty boxes, clipped columns, overlapping labels, inconsistent buttons, and HTML-looking links.
    - Add tests or visual checks for desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, editor density, and no raw API text states.
    - Record every new or changed route in `apiroutes.md`.

382. [ ] Add Doc Templates accessibility pass.
    - Verify keyboard editor, preview, validation messages, approval modals, version history, import/export, rollback review, and action buttons.
    - Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic labels, and screen-reader-friendly validation messages.
    - Add tests or accessibility checks for keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.
    - Record every new or changed route in `apiroutes.md`.

383. [ ] Add Doc Templates post-deploy smoke.
    - Add deployed-app smoke coverage for loading Doc Templates, filtering views, opening detail, creating draft, preview render, validation, approval, disable, export, degraded state, and no blank screen.
    - Store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes in release documentation.
    - Add tests for smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

384. [ ] Add final Doc Templates production acceptance gate.
    - Require route documentation, permission tests, render tests, validation evidence, approval evidence, generated-document lineage, legal/brand checks, rollback evidence, smoke coverage, visual checks, accessibility, no demo data, no raw API labels, and owner approval.
    - Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.
    - Add tests for acceptance-gate pass, failure, stale evidence, missing route documentation, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.

385. [ ] Add Doc Templates clause library.
    - Support reusable legal, operational, customer, carrier, billing, claims, compliance, and signature clauses with owner, approval state, version, scope, and audit history.
    - Prevent unapproved, expired, restricted, or incompatible clauses from being inserted into production templates.
    - Add tests for clause creation, approval, versioning, insertion, restricted clause blocking, expired clause blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

386. [ ] Add Doc Templates conditional logic governance.
    - Define safe rules for when sections, clauses, fields, tables, signatures, and disclaimers show or hide based on source data.
    - Test conditions against safe sample data and selected source records before publish, with no silent failures allowed.
    - Add tests for valid conditions, invalid conditions, missing data, fallback behavior, publish blocking, permissions, and render output.
    - Record every new or changed route in `apiroutes.md`.

387. [ ] Add Doc Templates signature field governance.
    - Define signer roles, required signatures, optional signatures, signature date rules, signer labels, signature order, missing-signature blockers, and audit evidence.
    - Apply signature rules consistently to BOLs, rate confirmations, claim packets, compliance packets, customer packets, and carrier packets.
    - Add tests for required signatures, optional signatures, signature order, missing-signature blocker, date formatting, permissions, and generated document output.
    - Record every new or changed route in `apiroutes.md`.

388. [ ] Add Doc Templates preview compare.
    - Compare old vs new rendered output before publishing a new template version.
    - Highlight changed clauses, variables, redactions, page count, signatures, terms, layout, and generated document risk.
    - Add tests for render comparison, changed field detection, page count change, redaction change, approval blocking, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

389. [ ] Add Doc Templates dependency map.
    - Show packets, customers, carriers, lanes, document types, workflows, generated documents, scheduled jobs, and selection rules that depend on a template.
    - Use dependency evidence for rollback, disable, deprecation, migration, and release review.
    - Add tests for dependency discovery, permission redaction, missing dependency handling, rollback review linkage, and route documentation.
    - Record every new or changed route in `apiroutes.md`.

390. [ ] Add Doc Templates deprecation workflow.
    - Support deprecating templates without breaking existing generated documents, active workflows, packet generation, or audit lineage.
    - Track replacement template, effective date, reason, owner, affected workflows, and migration state.
    - Add tests for deprecation, replacement selection, active workflow preservation, generated document preservation, permissions, and audit events.
    - Record every new or changed route in `apiroutes.md`.

391. [ ] Add Doc Templates migration tool.
    - Move selected document generation workflows, selection rules, customer scopes, carrier scopes, and packet rules from an old template version to a new version safely.
    - Require preview, affected-record list, rollback plan, approval, and audit history before migration.
    - Add tests for migration preview, approved migration, rollback, partial failure, permission denial, and generated document lineage preservation.
    - Record every new or changed route in `apiroutes.md`.

392. [ ] Add Doc Templates render performance guard.
    - Prevent huge templates, broken loops, runaway conditions, excessive pages, unsupported assets, and slow renders from degrading production.
    - Enforce render timeouts, payload limits, page limits, asset limits, and safe failure states.
    - Add tests for render timeout, oversized template, loop prevention, page limit, asset limit, degraded state, and no blank screen.
    - Record every new or changed route in `apiroutes.md`.

393. [ ] Add Doc Templates data quality dashboard.
    - Surface missing approvals, invalid variables, stale legal terms, duplicate active templates, render failures, broken selection rules, deprecated template use, and missing lineage.
    - Provide safe remediation actions and bulk review where permitted.
    - Add tests for each data quality issue, remediation action, false-positive suppression, permissions, tenant isolation, and audit events.
    - Record every new or changed route in `apiroutes.md`.

394. [ ] Add Doc Templates per-template-type acceptance gates.
    - Define final acceptance gates for BOL, labels, rate confirmation, invoice packet, claim packet, compliance packet, customer packet, carrier packet, LTL packet, and custom customer documents.
    - Require render evidence, data-source contract evidence, validation evidence, approval evidence, lineage, redaction, export/download, accessibility, and route documentation per template type.
    - Add tests for each template-type gate, missing evidence, stale evidence, permission failure, route documentation mismatch, and release blocker reporting.
    - Record every new or changed route in `apiroutes.md`.
