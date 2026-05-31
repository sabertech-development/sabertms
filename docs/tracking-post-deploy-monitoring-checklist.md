# Tracking post-deploy monitoring checklist

Tracking post-deploy monitoring verifies that the Tracking tab remains safe after release. It covers route health, latency, mutations, provider integrations, STLoads visibility, customer communication, exports, and operator-impact signals. Monitoring evidence must use production telemetry or approved smoke-test evidence only; it must not rely on demo rows or placeholder data.

This checklist adds no runtime route. It monitors existing Tracking, Loads, STLoads, provider, outbox, export, customer-update, and audit routes.

## First hour

FirstHourReviewWindow begins when the Code Engine revision receives production traffic and ends 60 minutes later.

| Signal | Owner | Severity guide | Evidence |
| --- | --- | --- | --- |
| tracking route error rate | backend owner | critical when 5xx or auth/permission errors spike above baseline | route, status, count, company, revision |
| tracking query latency | database owner | high when p95 exceeds documented target | p50/p95/p99, slow query notes, database health |
| tracking mutation failures | backend owner | critical when ETA, location, milestone, check call, exception, retry, or customer update writes fail unexpectedly | route, operation, error code, correlation id |
| stale tracking spike | operations owner | high when stale tracking count grows outside release baseline | stale count, affected queues, owner |
| no GPS spike | operations owner | high when no-GPS count spikes for active loads | count, provider, carrier, affected lanes |
| GPS provider failures | integration owner | critical when provider health, webhook, mobile, carrier portal, or GPS retry failures spike | provider, route, retry state, dead-letter reason |
| customer update failures | customer success owner | high when customer-safe updates fail or reject unexpectedly | customer, route, template, safe error |
| STLoads visibility failures | integration owner | critical when active loads lose board visibility or reconciliation | STLoads route, handoff id, load id, error |
| export failures | backend owner | high when tracking export fails, times out, or omits required audit evidence | export id, filter, row count, audit status |
| outbox pending/retry/dead-letter backlog | integration owner | high when pending/retry/dead-letter grows above threshold | state count, oldest age, provider |

## First day

FirstDayReviewWindow begins when first-hour review closes and ends 24 hours after production traffic starts.

| Signal | Owner | Severity guide | Evidence |
| --- | --- | --- | --- |
| provider health trend | integration owner | high when degradation persists or repeats | provider health snapshots |
| manual override volume | operations owner | high when overrides exceed baseline or lack reasons | override count, reason, actor |
| customer visibility rejections | customer success owner | high when safe customer updates are blocked unexpectedly | route, customer, reason |
| privacy policy access and audit review | backend owner | critical when privacy settings are unavailable or unaudited | route, company, audit evidence |
| tracking export volume and duration | backend owner | high when export volume or duration exceeds target | export count, duration, failure rate |
| route error trend | backend owner | critical when first-hour errors continue | route, status, count |
| query latency trend | database owner | high when p95 remains above target | p95/p99, query-plan notes |
| STLoads visibility trend | integration owner | critical when reconciliation remains unhealthy | affected loads and handoffs |

## Owners

- backend owner: route error rate, mutation failures, export failures, privacy route health, audit route evidence
- database owner: query latency, migration health, query plans, index regressions
- integration owner: GPS provider failures, webhooks, mobile/carrier intake, STLoads visibility failures, outbox backlog
- operations owner: stale tracking spike, no GPS spike, manual overrides, operator workflow impact
- customer success owner: customer update failures, customer visibility rejections, customer-impact escalation

## Evidence requirements

Every finding records:

- signal id
- review window
- route or workflow
- company
- revision
- severity
- first detected time
- owner
- action
- current status
- resolution
- correlation id or evidence link
- post_deploy_release_decision

The executable script writes `TrackingPostDeployMonitoringEvidence`. Release follow-up is blocked when critical signals remain open, required owners are missing, evidence is absent, or the release decision is not accepted.

## Release gate

BlockOnCritical must be used for production post-deploy review. Critical findings require owner assignment, mitigation, rollback or forward-fix decision, and recorded resolution before the Tracking release is considered stable.
