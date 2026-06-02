# Operations Browser Support And Accessibility Gates

This gate defines the supported browser matrix and accessibility release rules for the Saber TMS Operations section. It preserves the current dark, dense, professional visual contract while making every core workflow operable by keyboard, readable on supported screens, and safe for assistive technology.

## Supported Browser Matrix

Production support covers:

- Chrome current and previous major version on Windows.
- Edge current and previous major version on Windows.
- Firefox current and previous major version on Windows.
- Safari current and previous major version on macOS.
- iPadOS Safari current major version for tablet review workflows.
- Android Chrome current major version for narrow-screen review workflows.
- Edge on Windows tablet for dispatcher and supervisor review workflows.

Unsupported browsers may receive the same application shell, but failures in unsupported browsers do not block release unless the same failure reproduces in the supported matrix.

## Covered Routes

The gate covers these Operations browser routes:

- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`
- `/document-templates`
- `/customers`
- `/carriers`
- `/shippers`
- `/locations`
- `/assets`

These routes must keep backend-owned data, route-owned empty states, route-owned error states, no placeholder data, and no browser-invented records.

## Accessibility Target

Operations targets WCAG 2.2 AA for production release.

Every covered workflow must preserve:

- Keyboard access for command bars, tabs, saved views, filters, tables, pagination, row selection, inspectors, drawers, modals, exports, create actions, retry actions, and destructive confirmations.
- Focus visibility on dark backgrounds for buttons, links, inputs, selects, filter chips, tab controls, table rows, scroll regions, inspector controls, modals, and retry/error controls.
- Contrast for text, icons, disabled states, muted labels, badges, status chips, table borders, focus rings, and selected rows.
- Reduced motion support for loading states, panel transitions, drawer movement, modal entry, row selection effects, and focus effects.
- Screen-reader labels for tables, command controls, status regions, row actions, inspector sections, destructive actions, field errors, loading states, empty states, and route-level alerts.
- Native semantics where practical: buttons for commands, links for navigation, tables for tabular records, column scopes, named regions, and status/live regions for async changes.

## Dense Table And Narrow Screen Rules

Dense operations tables must remain usable on narrow screens:

- Wide tables keep horizontal scrolling instead of converting records into placeholder cards.
- Header and cell alignment must remain stable during loading, refresh, pagination, sort, filter, and selection changes.
- Inspectors may become sheets or stacked panels, but they must remain scrollable and must not trap focus.
- Command bars may wrap, but controls must keep stable labels, hit targets, disabled states, and focus order.
- No text may overlap adjacent controls or hide row values.
- Empty, loading, error, denied, stale, and degraded states must not create fake rows or browser-invented records.

## Manual QA Evidence

Manual QA is required for each covered route before production release. Evidence must record:

- Environment, commit, image, tester, date, browser, viewport, and signed-in account.
- Keyboard path through command bar, filters, table rows, inspector, primary action, error/empty state, and escape/close action.
- Focus visibility result.
- Contrast review result for the dark theme.
- Reduced motion result when reduced motion is enabled.
- Screen-reader label or accessibility tree spot check.
- Narrow-screen table scroll result.
- Any failed check, owner, severity, remediation task, and release decision.

## Release Blocking Rules

Release is release blocked when any supported browser cannot complete a core route workflow; keyboard access fails for a core action; focus is invisible; contrast blocks reading or status recognition; reduced motion creates unusable movement; screen-reader labels are missing for core controls; dense operations tables are unusable on narrow screens; placeholder data appears in a normal account; browser-invented records appear; or manual QA evidence is missing.

Accessibility exceptions must name the affected route, user role, failed WCAG 2.2 AA area, customer or operator impact, owner, remediation task, accepted risk, expiry date, and verification step. Exceptions tied to auth, company scope, destructive actions, export redaction, audit visibility, or customer-visible content cannot be accepted for production release.

## Repeatable Script

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-browser-accessibility-check.ps1
```

The script verifies that this gate and `apiroutes.md` stay aligned. Browser automation or manual QA evidence may be added on top of this check, but it may not weaken the browser matrix, WCAG 2.2 AA target, or no-placeholder/no-browser-invented-records requirements.
