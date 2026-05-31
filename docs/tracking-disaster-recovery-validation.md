# Tracking Disaster Recovery Validation

Targets:

- RTO: 4 hours.
- RPO: 15 minutes.

Restore validation must verify:

- Loads and tracking records.
- Load events, GPS evidence, check calls, customer updates, exceptions, provider webhooks, mobile events, carrier portal events, and outbox events.
- Provider settings, geofences, customer visibility rules, privacy policy, and audit rows.
- Attachments/document links referenced by tracking events.

Production readiness is blocked when restore evidence is missing, RTO/RPO cannot be met, or restored tenant boundaries cannot be verified.
