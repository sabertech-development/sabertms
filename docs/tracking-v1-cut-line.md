# Tracking v1 Cut Line

v1 production scope:

- Authenticated Tracking tab route and company-scoped tracking list.
- Tracking detail, tracking events, check calls, ETA, location, milestones, exceptions, GPS retry, customer updates, export, and dashboard routes.
- Provider configuration, provider health, geofence configuration, geofence events, customer visibility rules, privacy policy, manual override governance, mobile intake, carrier portal intake, provider webhooks, and outbox publishing.
- Route docs in `apiroutes.md`, migration rollback, smoke checks, production readiness gate, and post-deploy monitoring.

v1 blockers:

- Any cross-company tracking access.
- Missing auth, permission, CSRF, idempotency, or audit evidence on tracking mutations.
- Missing provider configuration, customer visibility, privacy, migration, or STLoads dependency control.
- Any production UI that renders demo tracking rows, fake map points, placeholder ETAs, or fabricated provider data.

Hardening after v1:

- Map rendering, notification delivery automation, predictive ETA, analytics, and advanced provider replay.

Later:

- ML-driven exception prediction and fully automated carrier score feedback loops.

Moving a v1 blocker to hardening requires explicit engineering, operations, and business approval.
