# Command Center Dashboard Route Production Wiring Plan

This file defines the Command Center dashboard route as a visually polished, route-backed, fully operational operating summary inside the Command Center workspace. The dashboard must be completed before building deeper Command Center queue workflows underneath it.

## Scope Decision

This dashboard is the Command Center dashboard view, not a generic app home page and not a standalone marketing-style executive dashboard.

Dashboard is the Command Center health and drilldown surface. It is not the Command Center action queue.

- Dashboard summarizes.
- Search finds records.
- Command Center acts on work queues.

This pass does not build the Command Center action queue inside Dashboard. Queue routes may be used only as drilldown targets for operators who need to act on a dashboard signal.

The implementation must choose one canonical browser route for the Command Center dashboard and document it in `apiroutes.md` before the route is considered complete:

- Preferred canonical route: `/operations/dashboard`.
- Acceptable compatibility route: `/dashboard` only if it renders the same Command Center dashboard context or redirects safely to the canonical Command Center route.
- Acceptable query route only if nested routes are not available yet: `/operations?view=dashboard`.

Do not allow `/dashboard` and the Command Center dashboard route to drift into two separate products with different counts, filters, permissions, or drilldown behavior.

## Dashboard Purpose

The Dashboard must answer four questions without making the operator hunt:

- Is Command Center healthy right now?
- What Command Center work is at risk?
- What changed in the Command Center workload recently?
- Where should the operator click next inside the Command Center workspace?

The dashboard should feel like an executive and operations cockpit, not a placeholder library of cards. Every visible item must either be backed by a route, open a real detail view, or display a clear unavailable state with the missing route or permission reason.

## First View Layout

The first viewport should be dense, calm, and operational.

- Command Center shell context: left rail selection, active Dashboard tab, and no duplicate global dashboard framing.
- Header: page title, current time window, refresh state, source freshness, and permission-aware actions.
- KPI strip: compact route-backed metrics with trend and severity.
- Priority panels: grouped risk categories that route to the right workspace.
- Trend and health section: aging, failed handoffs, system health, and workload shape.
- Recent activity: route-backed events with timestamps, actor, source, and affected record.
- Inspector: contextual side panel for selected KPI, panel item, trend, or activity event.

The page should avoid a huge undifferentiated scroll. Sections should be visually grouped and navigable through tabs or segmented controls when there are enough sections to exceed a single working viewport.

## Required Dashboard Content

### Operational Summary KPI Strip

Include route-backed KPIs for:

- Total open Command Center work.
- New work since the selected time window started.
- Active loads.
- At-risk loads.
- Late pickups.
- Late deliveries.
- Open exceptions.
- Billing blockers.
- Load board or STLoads handoff issues.
- Missing documents.
- Sync, integration, or accounting failures.
- Unassigned work.
- SLA breached work.
- Work resolved today.
- Stale work that has not refreshed within freshness policy.

Each KPI must show:

- Current count or unavailable state.
- Severity state.
- Time window.
- Drilldown target.
- Last refreshed timestamp or data age.

### Priority Panels

Include priority panels for:

- Needs Attention.
- Late Risk.
- Unassigned Work.
- Billing Blockers.
- Tracking Exceptions.
- Document Gaps.
- Failed Handoffs.
- Manager Review.
- Stale Or Degraded Sources.
- Recently Resolved.

Each panel row must include:

- Record label.
- Source system.
- Age.
- Owner or unassigned state.
- Reason it appears.
- Primary drilldown route.
- Whether the row is actionable now, view-only, blocked, stale, or degraded.
- Permission-safe blocked reason when action is not allowed.

### Trend And Health Section

Include operational health signals for:

- Overdue trend.
- Queue aging.
- Owner workload.
- Queue throughput.
- Opened versus resolved work.
- SLA breach trend.
- Reopen trend.
- Source system health.
- Failed action trend.
- Recent recovery or degraded source status.

Charts must be backed by API data. If a chart cannot load, show a compact unavailable state and keep the rest of the dashboard usable.

### Recent Activity

Include recent activity for:

- Load created.
- Task assigned.
- Exception opened.
- Exception resolved.
- Document uploaded.
- Invoice sent.
- Load board handoff succeeded.
- Load board handoff failed.
- Integration sync recovered.
- Integration sync degraded.

Each activity event must route to the affected record where possible.

### Inspector

The inspector should explain the selected metric or item without becoming another action queue.

Include:

- Why the metric matters.
- Source route or backend contract.
- Affected records.
- Safe next action.
- Related Command Center queue when applicable.
- Redacted support details collapsed by default.
- Permission state and audit evidence when restricted.

### Command Center Tab Context

The dashboard must make its position inside Command Center obvious without duplicating the future queue UI.

Include:

- Active Command Center tab state for Dashboard.
- Adjacent tabs or route controls for Work Queue, Exceptions, Follow-ups, Analytics, and Saved Views only when those routes are real or intentionally unavailable with reasons.
- Shared Command Center time window and saved view context where supported.
- Clear return behavior from queue drilldowns back to the same dashboard state.
- URL state for selected KPI, panel, time window, and inspector item where practical.

## Behavior Rules

- Dashboard is read-mostly.
- Dashboard actions are limited to refresh, time window changes, layout/view preferences, and permitted exports.
- Operational actions drill into a Command Center queue route, `/search`, or a detail route.
- Cards must not be dead. A card either routes, opens inspector detail, or shows why it is unavailable.
- Demo, fake, or scaffold rows are not allowed in production view.
- Loading, empty, error, unauthorized, and degraded data states must be explicit and polished.
- Permission and redaction decisions must come from backend responses, not frontend-only hiding.
- Dashboard counts must reconcile with Command Center queue counts or show an explicit freshness/degraded explanation.
- Refresh must not erase selected tab, KPI, time window, inspector, or return context unless the selected record no longer exists.

## Routing Contract

### Browser Routes

- `/operations/dashboard` - preferred Command Center dashboard route.
- `/operations?view=dashboard` - acceptable temporary Command Center dashboard route if nested routing is not yet implemented.
- `/dashboard` - compatibility route only; must render the same Command Center dashboard context or redirect safely.
- `/operations` - Command Center root or queue drilldown target.
- `/operations?queue=:queue_key` - Command Center queue drilldown.
- `/operations?queue=:queue_key&source=:source_key` - Command Center source-filtered queue drilldown.
- `/search` - cross-record search drilldown target.
- `/loads/:load_id` - load detail.
- `/tasks/:task_id` - task detail.
- `/load-boards/:post_id` - load board post detail.
- `/tracking` - tracking workspace.
- `/documents/:document_id` - document detail.
- `/accounting` - accounting and billing workspace.
- `/reporting` - reporting workspace.

### Dashboard API Routes

- `GET /api/dashboard` - full dashboard payload.
- `GET /api/dashboard/summary` - KPI and summary payload.
- `GET /api/dashboard/loads` - dashboard load signals.
- `GET /api/dashboard/exceptions` - dashboard exception signals.
- `GET /api/dashboard/tasks` - dashboard task signals.
- `GET /api/dashboard/health` - system and source health.
- `GET /api/dashboard/activity` - recent dashboard activity.
- `GET /api/dashboard/records/:record_kind/:record_id` - inspector record lookup.
- `POST /api/dashboard/refresh` - explicit refresh.
- `GET /api/dashboard/preferences` - dashboard preferences.
- `POST /api/dashboard/preferences` - save dashboard preferences.
- `GET /api/dashboard/layouts` - saved dashboard layouts.
- `POST /api/dashboard/layouts` - create dashboard layout.
- `GET /api/dashboard/layouts/:layout_id` - load dashboard layout.
- `PATCH /api/dashboard/layouts/:layout_id` - update dashboard layout.
- `DELETE /api/dashboard/layouts/:layout_id` - delete dashboard layout.
- `GET /api/operations/command-center` - queue count reconciliation and drilldown dependency.
- `GET /api/operations/command-center/summary` - preferred Command Center-scoped summary route if added.
- `GET /api/operations/command-center/activity` - preferred Command Center-scoped activity route if added.
- `GET /api/operations/command-center/health` - preferred Command Center-scoped source-health route if added.

### Drilldown Rules

- Late pickups route to `/operations?queue=late_risk&source=tracking`.
- Late deliveries route to `/operations?queue=late_risk&source=tracking`.
- Billing blockers route to `/operations?queue=billing_blockers`.
- Failed load board or STLoads handoffs route to `/operations?queue=failed_handoffs`.
- Missing documents route to `/operations?queue=document_blockers`.
- Unassigned work routes to `/operations?queue=unassigned_work`.
- SLA breached work routes to `/operations?queue=sla_breached`.
- Stale source work routes to `/operations?queue=degraded_sources`.
- Manager review routes to `/operations?queue=manager_review`.
- Recently resolved work routes to `/operations?queue=resolved&window=:time_window`.
- Search all exceptions routes to `/search?scope=operations&q=exception`.
- Specific records route to their detail pages when ids are available.

## Visual Polish Acceptance Criteria

- The page matches the existing dark enterprise operations style.
- The first viewport clearly reads as the Dashboard tab inside Command Center.
- No feature-library, scaffold, readiness, or placeholder copy appears in production UI.
- KPI cards use stable dimensions and do not shift during loading or refresh.
- Section controls prevent one long uncontrolled scroll.
- Text does not overlap or overflow at laptop and desktop widths.
- Dense data remains scannable with compact typography and clear severity states.
- Buttons use clear verbs and are disabled with reasons when unavailable.
- Inspector content is structured and does not obscure the main dashboard.
- Empty states are useful and route-aware.
- Error states identify the failed dashboard section without blanking the whole page.
- Keyboard focus, hover, selected, loading, disabled, and unauthorized states are visible.
- The Command Center dashboard route does not show two competing headers, two active nav states, or duplicated global dashboard controls.
- Horizontal tab overflow is handled without clipping text or hiding critical controls.

## Operational Acceptance Criteria

- Every metric is route-backed or explicitly unavailable with a backend reason.
- Refresh hits `POST /api/dashboard/refresh` or the established dashboard refresh contract.
- Time window changes affect dashboard API requests.
- Saved layout and preference controls use dashboard preferences or layout routes.
- Export controls are permissioned and hidden or disabled when unsupported.
- Inspector data is loaded from route-backed records or embedded dashboard payloads.
- Activity events route to affected records when ids exist.
- Redacted fields are marked and do not leak restricted values.
- Dashboard data freshness is visible.
- Dashboard failures do not block navigation to Search, Operations, or detail pages.
- Dashboard counts are traceable to Command Center queue filters, source modules, or documented dashboard-only aggregation rules.
- Back and forward navigation preserve Command Center dashboard tab state and selected drilldown context.
- The compatibility `/dashboard` route cannot show stale or divergent Command Center data.

## Out Of Scope For This Dashboard Pass

The following remain Command Center work and should stay in `commandcenter.md` until the dashboard is complete:

- Queue action table.
- Assign, escalate, snooze, and resolve flows.
- Bulk review actions.
- Command Center inspector hydration.
- Work queue ownership workflows.
- Operator action audit workflows.

## Dashboard Production Task List

Complete these tasks in order. Remove a task only after the implementation is complete, `apiroutes.md` records every browser and API route touched or confirmed, targeted checks pass, and the handoff names changed files, checks, and remaining risk. Do not compile, build, commit, push, deploy, or run broad checks for these tasks.

## Decisions Captured By The Task List

- Compatibility handling decision: whether `/dashboard` should remain a permanent compatibility render or later redirect to `/operations/dashboard`.
- Whether dashboard data should come from existing `/api/dashboard` routes, new Command Center-scoped `/api/operations/command-center/*` summary routes, or a hybrid with documented reconciliation.
- Exact queue keys accepted by `/operations?queue=:queue_key`.
- Return-state contract from queue drilldowns back to the dashboard tab.
- Permission matrix for dispatcher, manager, finance, tracking, support/admin, read-only, and auditor views.
- Saved view behavior: whether dashboard time window and filters are shared with Command Center saved views.
- Reconciliation tolerance between dashboard counts and queue counts.
- Freshness policy for each source module.
- Empty-state copy for a brand-new tenant with no Command Center work.
- Visual behavior for laptop-width screens with left rail, dashboard tabs, KPI strip, and inspector open.
