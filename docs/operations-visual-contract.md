# Operations Visual Contract

The Operations section must preserve the current dark, dense, professional operations visual language. It is an operator workspace for repeated dispatch, tracking, document, EDI, load board, and task work, not a marketing surface.

## Required Layout

- Operations tables remain horizontally scrollable so wide production columns stay visible without card fallbacks.
- Use compact segmented tabs for queue and state filters.
- Keep the stable right inspector visible on desktop and scrollable as a full-height sheet on narrow screens.
- Controls stay compact, text stays terse, and headings remain proportional to the working surface.

## Prohibited UI Drift

- no cartoon-like tabs
- no oversized cards
- no placeholder rows
- no verbose instructional copy
- no browser-invented business data
- no marketing copy

## Required States

- Loading, empty, error, stale, denied, and no-results states must be separate visual states.
- Empty states must say what happened without fabricating operations rows.
- Error states must use operator-safe language and preserve the current table, filters, and inspector layout where possible.
- Permission-denied states must not expose restricted routes, contact details, margin, cost data, audit payloads, or override details.

## CSS Contract

The shared Operations command center must expose these classes so regression tests can prevent drift:

- `operations-visual-contract`
- `operations-work-area`
- `operations-table-scroll`
- `operations-queue-tabs`
- `operations-inspector`
- `operations-layout-stable`
- `operations-state-empty`
- `operations-state-error`
- `operations-state-loading`

The visual contract is satisfied only when the source, CSS, tests, and route documentation remain aligned.

