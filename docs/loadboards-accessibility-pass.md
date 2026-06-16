# Load Boards accessibility pass

The Load Boards accessibility pass verifies that the production surface can be operated without a mouse and without relying on visual-only cues. STLoads remains the load board of record; this pass documents accessibility behavior for existing routes and controls.

This adds no backend route. It adds no API route, browser route, migration, IBM deployment route, build step, commit, git push, or deploy.

## Contract

Verify keyboard navigation, focus states, screen-reader labels, contrast, reduced motion, form errors, modal behavior, table semantics, and action confirmation flows.

Cover posting preview, bulk review, carrier response actions, diagnostics, exports, emergency stop, manager approval, and inspector navigation.

The `/load-boards` surface must keep focus visible through navigation, filtering, board table work, selected-row inspector work, confirmation dialogs, and route-backed actions. Focus must return to the invoking control after modal close or action completion.

## Route and surface coverage

Accessibility checks cover:

- `/load-boards`
- `GET /api/loadboard/loads`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`

The table uses semantic headers, row labels, action labels, status labels, and selected-row state. Disabled states must be announced with an accessible reason and must not hide the availability of route-backed work from assistive technology when the operator can request access.

## Required checks

Tests or accessibility checks cover keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.

Keyboard-only workflow must reach filters, saved views, posting preview, bulk review, carrier response actions, diagnostics when permitted, exports, emergency stop, manager approval, inspector navigation, and table pagination.

Reduced motion mode disables non-essential animation. Form errors must be linked to the affected fields. Confirmation dialogs must trap focus, expose title and consequence text to screen readers, support Escape/cancel behavior where safe, and require explicit confirmation for destructive actions.

## Audit

Accessibility validation is recorded through:

- `loadboard_accessibility_checked`
- `loadboard_accessibility_issue_blocked`
- `loadboard_accessibility_exception_reviewed`

Audit evidence includes route family, surface, control family, check type, result, reviewer, timestamp, and remediation reference.
