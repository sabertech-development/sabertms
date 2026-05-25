# Loads Browser Support

Loads is a dense operator workspace. Browser support must preserve table scanning, route-backed filters, inspector review, keyboard navigation, and safe empty/error states without demo records.

## Supported Desktop Browsers

Supported desktop browsers:

- Chrome current stable
- Edge current stable
- Firefox current stable
- Safari current stable on macOS

Desktop verification must cover table scrolling on both axes, sticky headers, command filters, saved view controls, pagination, bulk action selection, inspector drawer behavior, export link behavior, and keyboard navigation through rows and controls.

## Supported Tablet Browsers

Supported tablet browsers:

- iPadOS Safari current stable
- iOS Safari current stable for read-only inspection on phone-sized fallback views
- Android Chrome current stable
- Edge on Windows tablet current stable

Tablet verification must confirm that table scrolling remains available instead of converting operational rows into cards, the command bar wraps without overlap, filters remain reachable, and the inspector drawer either stacks below the table or opens as a scroll-contained sheet according to the active viewport.

## Workflow Matrix

| Workflow | Desktop expectation | Tablet expectation |
| --- | --- | --- |
| Table scrolling | Vertical page scroll and horizontal table scroll remain independent; row heights stay stable. | Horizontal table scroll remains available; page scroll must not trap the operator inside the table. |
| Inspector drawer | Right-side inspector drawer opens from `inspector=open`, owns its own vertical scroll, and keeps the selected row visible. | Inspector drawer stacks or becomes a full-height sheet with scroll-contained body. |
| Filters | Text, status, date, customer, carrier, owner, location, document, tracking, accounting, and STLoads filters update the route-backed query state. | Filters wrap into usable rows and remain keyboard reachable. |
| Keyboard navigation | Row selection, tab order, focus outline, and action buttons remain deterministic. | Keyboard navigation works with hardware keyboards and does not lose focus when the inspector opens. |
| Empty and error states | No records, partial failure, unavailable STLoads, and permission-denied states remain terse and non-placeholder. | Same behavior; no hidden overflow should conceal route errors. |

## Route Coverage

Browser support verification covers:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

No new backend route is introduced by this document.

## Unsupported Browser Behavior

Unsupported browser behavior must fail safely. The Loads tab may show a supported-browser notice or reduced layout, but it must not expose cross-company records, hidden mutation controls, stack traces, credentials, demo data, placeholder records, or unbounded export/import actions.

## Manual QA

Manual QA evidence must record browser, operating system, viewport, route tested, account role, result, and defect link when a defect exists. The QA pass must include at least one desktop browser and one tablet browser before release signoff.

## Release Checklist

Release checklist:

- Supported desktop browsers verified for table scrolling, inspector drawer, filters, and keyboard navigation.
- Supported tablet browsers verified for table scrolling, inspector drawer, filters, and keyboard navigation.
- Unsupported browser behavior verified safe.
- Route coverage recorded for list, detail, events, documents, export, bulk, import validation, and STLoads handoff.
- Any failed browser workflow is marked as a release blocker until fixed or explicitly cut from scope.
