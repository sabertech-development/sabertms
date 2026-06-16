# Tracking Appointment Reschedule Linkage

Tracking appointment reschedule linkage turns late-risk and facility-rule signals into safe operator tasks or actions instead of silent appointment drift.

Create safe reschedule actions or tasks when late-risk, missed appointment, detention risk, or facility rules indicate an appointment must be changed. Link reschedule status to load stops, facility contacts, customer notifications, carrier updates, tasks, and audit history.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/dashboard/actions/create-task`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `GET /api/loadboard/loads/:id`

Test coverage includes reschedule trigger, task creation, notification preview, stop update linkage, stale appointment handling, permissions, and audit events. Stale appointment handling must keep the original appointment visible, mark the reschedule status, and require an authorized update before customer or carrier messages claim a new appointment.

Linkage rules:
- Trigger from late risk, missed appointment, detention risk, or facility rules.
- Task creation must target the correct owner or queue and block active duplicates.
- Notification preview must show customer-safe and carrier-safe wording before send.
- Stop update linkage must preserve before and after appointment values and route evidence.

Audit events include `tracking_reschedule_required`, `tracking_reschedule_task_created`, and `tracking_reschedule_notification_previewed`. Audit evidence must include actor, company id, load id, stop id, trigger reason, task id when present, notification preview state, stale appointment state, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
