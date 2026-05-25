# Loads WCAG Target

WCAG 2.2 AA is the Loads accessibility target.

Loads is a dense dark theme operator workspace. Accessibility verification must preserve contrast, focus order, keyboard navigation, table semantics, screen-reader labels, and reduced motion behavior while keeping the interface terse and production focused.

## Required Checks

Contrast:

- Text and essential icon contrast must meet WCAG 2.2 AA contrast expectations.
- Dark theme surfaces, row selection, status chips, focus rings, and disabled states must remain distinguishable.
- Error, warning, stale, and unavailable states must not rely on color alone.

Focus order:

- Focus must move through the command bar, filters, table, pagination, bulk actions, inspector drawer, and row actions in a predictable order.
- Opening `inspector=open` must not strand focus behind the drawer.
- Closing or clearing the inspector must return focus to a stable Loads workspace target.

Keyboard navigation:

- Keyboard navigation must support command controls, table row selection, filter chips, pagination, export, bulk actions, inspector sections, and retry actions.
- Enter and Space activation must match visible button or link semantics.
- Escape behavior must not discard unsaved work or trigger hidden mutations.

Table semantics:

- The production load table must keep native table semantics.
- Column headers must expose `scope=col` or equivalent semantics.
- Selected rows must expose selected state.
- Horizontal table scrolling must not remove table semantics.

Screen-reader labels:

- Icon-only or terse controls must have screen-reader labels.
- Row labels must identify load number, status, origin, and destination.
- Disabled controls must announce the reason, such as not permitted, closed load, queued, or retry later.

Reduced motion:

- Loading, drawer, and panel transitions must remain usable when reduced motion is requested.
- Required workflow state must not depend on animation alone.

## Route Coverage

Accessibility verification covers:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

This document adds no backend route.

## Evidence

Required evidence:

- automated test coverage for stable labels, focus hooks, disabled states, and table semantics where practical
- manual QA for contrast, focus order, keyboard navigation, table semantics, screen-reader labels, and reduced motion
- browser and viewport notes tied to the Loads browser support matrix
- affected route or frontend surface for every exception

## Accessibility Exceptions

Every accessibility exception must record:

- affected workflow
- affected user group
- route or frontend surface
- severity
- owner
- remediation task
- verification step
- release blocker status

No accessibility exception may be closed without verification evidence.

## Release Gate

Production release is blocked when contrast, focus order, keyboard navigation, table semantics, or screen-reader labels fail a core Loads workflow. Remediation is required before production when accessibility blocks creating, finding, reviewing, exporting, updating, or handing off loads.
