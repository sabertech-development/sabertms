# Tracking Conflicting Update Resolution

Tracking conflicting update resolution prevents risky state changes when trusted sources disagree about the same load.

Detect conflicts such as provider says delivered, manual check call says in transit, geofence says arrived, ETA says late, or customer says appointment changed. Require safe resolution with selected source of truth, reason, evidence, owner, and audit history before syncing risky state changes.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/conflicts/:conflict_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/dashboard/actions/create-task`

Test coverage includes conflict detection, resolution, unresolved conflict blockers, source-of-truth selection, permissions, notifications, and audit events. Unresolved conflict blockers must stop automatic load-state sync, customer-visible milestone updates, closeout, billing handoff, and unsafe public messages until an authorized owner resolves the conflict.

Resolution requirements:
- Selected source of truth.
- Reason and evidence.
- Owner or queue.
- Preserved conflicting facts.
- Notification routing for affected owner, customer team, or manager where permitted.
- Immutable audit history.

Audit events include `tracking_conflict_detected`, `tracking_conflict_resolved`, and `tracking_conflict_blocked_sync`. Audit evidence must include actor, company id, load id, conflict id, selected source, reason, evidence references, notified roles, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
