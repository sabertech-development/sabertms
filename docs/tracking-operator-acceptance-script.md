# Tracking Operator Acceptance Script

Required roles:

- Dispatcher
- Tracking specialist
- Supervisor
- Admin

Acceptance steps:

1. Open Tracking and confirm active tracking records load from backend data only.
2. Filter stale tracking and resolve one stale item with a check call.
3. Update ETA with source and reason.
4. Update location with source, reason, and trust score evidence.
5. Mark pickup or delivery milestone with expected load version.
6. Create, escalate, update, and resolve a tracking exception.
7. Send customer update with visibility-safe payload only.
8. Create a related task from a tracking exception.
9. Retry failed GPS/provider integration.
10. Export the current tracking view and verify restricted fields are absent.
11. Review audit evidence for each mutation.
12. Admin reviews provider health, manual overrides, outbox, and privacy policy.

Production signoff requires expected results recorded for every role and no unresolved blocker.
