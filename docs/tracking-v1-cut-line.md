# Tracking v1 Cut Line

The Tracking tab cut line separates required production scope from later enterprise hardening. Every item must keep its scope label visible in the implementation tracker until production signoff.

| Item | Scope | Production rule |
| --- | --- | --- |
| Company-scoped tracking list | `scope: v1` | Required for operator tracking views. |
| Operator console table, saved views, filters, and inspector | `scope: v1` | Required first-screen workflow; must use backend data, preserve URL/state, and keep the inspector usable without demo rows. |
| Operator console check-call, ETA risk, stale tracking, and no GPS queues | `scope: v1` | Required first release triage surface for active operations. |
| Operator console customer updates and audit trail | `scope: v1` | Required for customer-safe communication evidence and internal accountability. |
| Tracking detail and event history | `scope: v1` | Required for load-level tracking review and audit evidence. |
| Check calls, ETA, location, and milestones | `scope: v1` | Required for operator updates. |
| Exceptions, customer updates, export, and dashboard | `scope: v1` | Required for dispatcher workflow and customer-safe visibility. |
| Mobile intake, carrier portal intake, provider webhooks, and outbox publishing | `scope: v1` | Required for external tracking intake and delivery evidence. |
| Geofence configuration and geofence events | `scope: v1` | Required for facility milestone automation where enabled. |
| Company-scoped auth, CSRF, idempotency, and audit evidence | `scope: v1 blocker` | Cannot be deferred without written approval. |
| Provider configuration | `scope: v1 blocker` | Cannot be deferred without written approval. |
| Customer visibility rules | `scope: v1 blocker` | Cannot be deferred without written approval. |
| Privacy policy and consent controls | `scope: v1 blocker` | Cannot be deferred without written approval. |
| STLoads dependency control | `scope: v1 blocker` | Cannot be deferred without written approval. |
| Map rendering | `scope: hardening` | May degrade without fake geometry or placeholder locations. |
| Predictive ETA | `scope: hardening` | May ship after v1 when it does not replace operator-entered ETA evidence. |
| Notification delivery automation | `scope: hardening` | Intent must be recorded even if delivery automation is deferred. |
| Provider automation | `scope: hardening` | May ship after v1 when manual/provider-safe tracking remains available. |
| Advanced provider replay | `scope: hardening` | May ship after v1 when manual retry remains available. |
| Legal hold workflow | `scope: hardening` | The legal hold workflow may remain governed by existing route controls until a fuller operator queue is required by operations or counsel. |
| ML-driven exception prediction | `scope: later` | Not required for v1 production release. |
| Automated carrier score feedback | `scope: later` | Not required for v1 production release. |

Moving a v1 blocker to hardening or later requires explicit business owner approval, engineering owner approval, and release owner approval. The approval record must name the route contract, workflow owner, accepted risk, compensating control, rollback plan, and expiration or revisit date.

Scope drift approval:

- New work cannot enter v1 unless the business owner, engineering owner, and release owner approve it against the same route contract and rollback evidence used for blockers.
- The v1 console cannot defer table, saved views, filters, inspector, check-call workflow, ETA risk, stale tracking, no GPS queues, customer updates, or audit trail without written approval.
- Hardening and later work must not backfill fake tracking data, placeholder map geometry, or fabricated provider events into the v1 operator console.

Production blockers:

- Cross-company tracking access.
- Missing auth, permission, CSRF, idempotency, or audit evidence on tracking mutations.
- Missing provider configuration, customer visibility, privacy, migration, or STLoads dependency control.
- Any production UI that renders demo tracking rows, fake map points, placeholder ETAs, or fabricated provider data.

This cut line changes no route by itself. It governs release scope, implementation tracker labels, approval requirements, and production signoff.
