# Tracking Offline Manual Fallback Queue

The Tracking offline manual fallback queue keeps operators moving when automated tracking sources are unavailable or degraded.

Add a queue of loads requiring manual check calls when providers, telematics, geofence processing, webhooks, or ETA services are unavailable. Prioritize fallback work by late risk, customer priority, appointment time, stale duration, owner, and escalation state.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/tracking/provider-health`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/dashboard/actions/create-task`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`

Test coverage includes outage queue creation, prioritization, manual fallback completion, provider recovery, duplicate prevention, permissions, and audit events. Duplicate prevention must block repeated active fallback work for the same load, outage reason, and stale-source window. Provider recovery must remove or downgrade queued fallback work only when fresh company-scoped tracking data is available.

Queue rules:
- Late risk, customer priority, appointment time, stale duration, owner, and escalation state determine sort order.
- Manual fallback completion requires a valid check call, actor, timestamp, location, and outcome.
- Permission denial must not expose restricted carrier, driver, customer, or contact data.
- Read-only degraded mode keeps the queue visible where permitted and disables unsafe provider retry actions when the source is unavailable.

Audit events include `tracking_manual_fallback_queued`, `tracking_manual_fallback_completed`, and `tracking_manual_fallback_duplicate_blocked`. Audit evidence must include actor, company id, load id, outage source, priority factors, queue state, route, idempotency key where present, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
