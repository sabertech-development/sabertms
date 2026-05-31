# Tracking Smoke Tests

Purpose: verify the production Tracking tab can be opened, reads only company-scoped load tracking data, exposes core operator actions, and rejects unauthenticated access.

Required browser route:

- `/tracking`

Required authenticated reads:

- `GET /api/auth/session`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Required authenticated actions:

- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`

Smoke expectations:

- Authenticated user can load `/tracking`.
- Tracking list responses are company scoped.
- Check-call, ETA update, exception resolution, and GPS retry actions require CSRF and idempotency headers.
- Unauthenticated tracking reads and writes return `authentication_required`.
- Tracking smoke data must come from the loadboard database; no demo rows, fake locations, or placeholder tracking records are permitted.
- STLoads remains the loadboard of record.
