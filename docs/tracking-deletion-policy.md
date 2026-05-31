# Tracking Deletion Policy

Tracking data must not be hard-deleted by normal operator routes.

Protected evidence:

- Tracking events
- GPS pings
- Check calls
- ETA changes
- Location updates
- Milestones
- Exceptions
- Customer updates
- Provider webhooks
- Mobile events
- Carrier portal events
- Outbox rows
- Audit rows

Allowed workflows:

- Correction event
- Suppression event
- Archive from active views
- Retention-controlled cleanup by reviewed operations job

Release is blocked if a normal API route hard-deletes tracking evidence or bypasses audit history.
