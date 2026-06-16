# Tracking Accessibility Pass

Tracking accessibility ensures the production surface remains usable by keyboard-only users, screen-reader users, and operators using reduced-motion or high-contrast environments.

Verify keyboard timeline navigation, filters, inspector, modals, bulk review, manual check-call forms, exports, and action buttons. Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, and screen-reader-friendly status messages.

Route coverage:
- Browser route: /tracking
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `GET /api/loadboard/loads/tracking/export`

Accessibility checks cover keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions. Modals and bulk review drawers must trap focus while open and restore focus to the invoking control when closed. Disabled actions must expose why the action is unavailable without relying on color alone.

Required controls:
- Timeline events must be reachable and named in chronological context.
- Filters must have explicit labels and preserve selected values for assistive technology.
- Tables must expose semantic table labels, sortable column state, and selected-row state.
- Status messages must announce loading, error, success, degraded, and retry states without raw API text.
- Reduced-motion mode must avoid motion-only feedback.

Audit evidence includes `tracking_accessibility_checked` with route, viewport, workflow, keyboard path, failure state, actor, timestamp, and unresolved issue summary when release validation is performed.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
