# Dashboard WCAG Target

## Scope

The operator dashboard targets WCAG 2.2 AA for production release. This target applies to the dashboard shell, load console, exceptions, my work, operational health, activity, inspector, filters, modals, and command controls.

Accessibility failures that block core operator work, hide data, expose unsafe actions, or prevent authenticated users from completing dashboard workflows are release blockers.

## Target

WCAG 2.2 AA is the dashboard accessibility target.

The dashboard is a dense dark theme application. Dark theme decisions must preserve contrast, keyboard access, focus visibility, labels, and reduced motion behavior.

## Verification Areas

Contrast:

- Text and essential icon contrast must meet WCAG 2.2 AA contrast expectations.
- Muted text, disabled controls, table borders, chip outlines, status tokens, and dark theme focus rings must remain readable on dashboard backgrounds.
- Color cannot be the only signal for status, severity, action availability, or error state.

Keyboard access:

- Core dashboard workflows must be reachable by keyboard.
- `/` focuses dashboard search.
- `r` refreshes dashboard state when focus is not inside an editable control.
- ArrowUp and ArrowDown move dashboard record selection.
- Enter opens the selected record route.
- Escape closes keyboard help before clearing inspector selection.
- Modals, drawers, filters, inspector controls, table rows, pagination controls, and command buttons must not trap focus.

Focus visibility:

- Visible focus must be present on command buttons, panel actions, filter chips, column controls, table rows, inspector controls, error retry controls, modal buttons, and links.
- Focus styling must be visible on the dark theme and must not rely on subtle color shifts alone.

Labels:

- Icon-only controls require accessible labels.
- Search, filters, refresh, density, columns, reset, export, bulk, help, inspector pin, inspector toggle, inspector close, and retry controls require stable labels.
- Loading, error, empty, stale, permission-denied, and unavailable states must be identifiable without demo or placeholder records.

Reduced motion:

- Dashboard transitions, inspector motion, modal appearance, drawer behavior, loading states, and focus effects must respect reduced motion preferences.
- Reduced motion mode must not remove state changes; it only reduces nonessential animation.

## Route Coverage

Accessibility verification must exercise these dashboard routes:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/health`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `PUT /api/dashboard/layouts/:layout_id`
- `DELETE /api/dashboard/layouts/:layout_id`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/refresh`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export`

## Evidence

Automated test evidence must cover:

- stable accessibility labels for dashboard controls
- keyboard shortcut source of truth
- focus target coverage for core workflow surfaces
- dark theme focus-visible CSS
- reduced motion CSS or documented no-motion behavior
- no demo or placeholder records in accessibility states

Manual QA evidence must cover:

- keyboard-only navigation through dashboard command controls
- filter drawer operation
- inspector open, close, pin, and action visibility
- table row selection and record opening
- modal close behavior
- screen-reader label spot checks for icon-only controls
- contrast review on the dark theme
- reduced motion preference review

## Remediation

Every failed accessibility check requires a remediation task with:

- affected section
- failed WCAG 2.2 AA area
- user impact
- route or frontend surface
- owner
- release blocker status
- verification command or manual QA step

No accessibility failure may be closed without verification evidence.

## Production Gate

Dashboard WCAG target work is complete only when:

- WCAG 2.2 AA is the recorded target
- contrast, keyboard access, focus visibility, labels, and reduced motion have automated test or manual QA evidence
- remediation tasks exist for every failed check
- release blocker failures are resolved before production deploy
- dark theme changes preserve operator readability and control visibility
