# Tracking Post-Deploy Monitoring Checklist

First hour:

- Tracking route error rate.
- Tracking query latency.
- Tracking mutation failures.
- Stale tracking spike.
- No GPS spike.
- GPS provider failure spike.
- Customer update failures.
- STLoads visibility failures.
- Export failures.

First day:

- Provider health trend.
- Manual override volume.
- Outbox pending/retry/dead-letter counts.
- Customer visibility rejection counts.
- Privacy policy access/audit review.
- Tracking export volume and duration.

Owners:

- Backend owner: route errors, mutations, outbox, exports.
- Database owner: query latency and migration health.
- Integration owner: provider health, GPS, webhooks, STLoads.
- Operations owner: stale tracking, no GPS, manual overrides.
- Customer success owner: customer update failures and visibility issues.

Every finding must include route, company, severity, first detected time, owner, action, and resolution.
