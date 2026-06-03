# Operations Visual Contract

The Operations section must preserve the current dark, dense, professional operations visual language. It is an operator workspace for repeated dispatch, tracking, document, EDI, load board, and task work, not a marketing surface.

## Visual Tokens

- The approved dark palette is a near-black application background, slightly raised blue-black work surfaces, cool gray text, restrained muted labels, and strong low-glare borders.
- Use blue-silver accents only for brand identity, active state, selected state, focus state, primary actions, and operator-relevant emphasis.
- The typography scale is compact: route titles are prominent but work-surface headings, table headers, tabs, buttons, badges, and inspector labels stay proportional to dense operations work.
- density rules favor readable dispatch throughput: tables, tabs, filters, inspectors, and toolbars stay compact without crowding, overlapping, or hiding controls.
- spacing rules use consistent panel padding, row rhythm, toolbar gaps, and inspector spacing so every Operations route feels like the same product.

## Responsive Density Rules

- The desktop density tier starts at 1440px. It keeps the left side rail visible, preserves a two-column work surface where the route supports it, keeps the right inspector docked, and uses compact table rows with horizontally scrollable production columns.
- The laptop density tier starts at 1280px. It keeps the side rail usable, allows top toolbars and command bars to wrap into compact rows, preserves table density, and keeps panel grids aligned without staggered cards.
- The narrow desktop density tier starts at 900px. It keeps the side rail interaction stable, allows inspectors to stack or become route-owned sheets where needed, preserves table horizontal scroll inside the work panel, and prevents the page shell from creating unusable horizontal scroll.
- The mobile-adjacent density tier starts below 900px. It favors vertical stacking, full-height inspector sheets, wrapped toolbars, compact tabs, and readable controls while preserving the same backend-owned data contract.
- table density uses compact rows, sticky headers, constrained columns, and ellipsis for long values; table cells must not expand until they collide with neighboring columns.
- toolbar wrapping must keep Refresh, New Load, filters, saved views, exports, density controls, and bulk actions visible and clickable without overlapping the brand banner or adjacent panels.
- inspector behavior keeps the inspector docked on desktop and laptop, stackable on narrow desktop, and sheet-like on mobile-adjacent screens with its own vertical scroll.
- side-rail interaction must remain readable, scrollable, and non-overlapping across every density tier.
- panel grids use stable tracks, equal-height rows where appropriate, and minimum usable widths before wrapping.
- minimum usable widths are 1180px for wide data tables inside their own scroll region, 320px for inspectors, 280px for command panels, and 44px minimum interactive target height where the visual contract allows.

## Dark Theme Accessibility Contrast Rules

- text contrast must stay readable on the approved dark surfaces for route titles, body text, table cells, buttons, tabs, inspector values, and action labels.
- muted text contrast must remain strong enough for repeated dispatcher use; muted labels may be quieter than primary text but cannot disappear into panel backgrounds.
- border contrast must keep boxes, tables, inspectors, tab strips, and filters visibly separated without high-glare outlines.
- focus ring contrast must be obvious on every keyboard-focusable control and must not rely on subtle color shifts alone.
- disabled state contrast must make disabled controls distinguishable from enabled controls while preserving readable reason text where a reason is needed.
- selected state contrast must clearly separate active tabs, selected rows, selected cards, and pressed filters from normal and hover states.
- warning state contrast and error state contrast must communicate operational risk without washing out text on the dark theme.
- keyboard focus must be visible on buttons, links, inputs, selects, table rows, tabs, route actions, modal controls, and inspector actions.

## Required Layout

- Operations tables remain horizontally scrollable so wide production columns stay visible without card fallbacks.
- Module counts must render as a compact horizontal KPI strip, not as a vertical card stack.
- Use compact segmented tabs for queue and state filters.
- Keep the stable right inspector visible on desktop, contextual to the selected row, and scrollable as a full-height sheet on narrow screens.
- Controls stay compact, text stays terse, and headings remain proportional to the working surface.

## Command Center Summary Card Rules

- Module totals must render in an equal-height responsive grid with stable column tracks and no staggered or overlapping card blocks.
- Each card must show the module name, total count, blocker count, and one compact severity indicator with consistent alignment.
- Summary cards stay dense and operational; they must not become oversized marketing or dashboard cards.
- Narrow and wide desktop viewports must preserve card alignment, readable labels, and visible borders.

## Prohibited UI Drift

- no raw links for commands
- no overlapping table text
- no weak invisible borders
- no decorative blobs
- no nested cards
- no toy-like pills
- no placeholder data
- no verbose explanatory UI copy
- no cartoon-like tabs
- no oversized cards
- no placeholder rows
- no verbose instructional copy
- no browser-invented business data
- no marketing copy
- no raw route/debug panels in the operator inspector

## Required States

- Loading, empty, error, stale, denied, and no-results states must be separate visual states.
- Empty states must say what happened without fabricating operations rows.
- Error states must use operator-safe language and preserve the current table, filters, and inspector layout where possible.
- Permission-denied states must not expose restricted routes, contact details, margin, cost data, audit payloads, or override details.

## Standard State Rules

- No records states use the label `No records` and never synthesize rows, loads, tenders, tasks, documents, carriers, customers, or locations.
- Loading states use the label `Loading`, preserve table or panel dimensions, and must not render fake records.
- Request failed states use the label `Request failed`, keep filters and inspector context where usable, and provide a retry-safe next step.
- Degraded states use the label `Degraded`, explain partially available data, and keep usable rows visible while unsafe actions stay paused.
- Permission denied states use the label `Permission denied` and must not expose restricted routes, contact details, margin, cost data, audit payloads, private notes, precise coordinates, or override details.
- No matching results states use the label `No matching results` for filtered empty results.
- All standard states must use concise operator-safe next steps with no raw route names, no internal enum codes, no SQL details, and no stack traces.

## Print And Export Visual Sanity Rules

- Exported content, downloaded reports, document previews, and printable views must use the paper surface contract, not the dark UI chrome.
- Printable and exported content must keep readable contrast, sane spacing, correct company identity, and no restricted fields.
- export UI controls separate from exported content; controls do not print inside reports, previews, document bodies, or downloaded content.
- Document previews use a readable paper background while the surrounding operator controls remain in the dark application theme.
- Print media hides navigation, side rail, top bar, feature headers, operator feedback, filters, inspectors, and export controls before printing.
- Restricted fields such as private notes, precise coordinates, margin, cost data, raw provider payloads, credentials, tokens, SQL details, and audit internals must not appear in printable or exported content unless the route permission contract explicitly allows them.

## Operator Action Timing Feedback Rules

- Meaningful route actions must provide immediate clicked, pending, saved, failed, retry available, and blocked feedback when the route can perform work.
- Create, validate, export, retry, publish, accept, reject, assign, upload, and bulk actions must prevent double-submit while a request is pending.
- Feedback must stay short and plain-English with no raw route names, no internal enum codes, no SQL details, and no stack traces.
- Blocked actions must explain the safe next state without pretending work succeeded.
- Retry available states must be visually distinct from saved states and must not clear the current table, filters, or inspector context.

## Production Copy Cleanup Rules

- Visible operator UI must not expose raw route names, raw error codes, internal enum names, placeholder labels, verbose helper copy, or engineering-only language.
- Use short plain-English labels that match dispatcher, tracking, billing, document, and network workflows.
- Technical details may appear only inside explicit technical details surfaces when they are useful for support, audit, or release verification.
- Technical details surfaces must use `.operations-technical-details`, `details[data-support-details]`, or `[data-technical-details="true"]` so smoke tests can distinguish support information from normal operator copy.
- Normal copy should name the next safe action instead of showing request paths, database errors, provider payload keys, stack traces, raw status tokens, or implementation notes.
- Copy checks cover Operations, Search, Dashboard, Loads, New Load, Tasks, Load Boards, Tracking, EDI, Documents, Document Templates, Customers, Shippers, Assets, Carriers, and Locations.

## CSS Contract

The shared Operations command center must expose these classes so regression tests can prevent drift:

- `operations-visual-contract`
- `operations-work-area`
- `operations-table-scroll`
- `operations-kpi-strip`
- `operations-module-kpi`
- `operations-queue-tabs`
- `operations-inspector`
- `operations-inspector-empty`
- `operations-inspector-active`
- `operations-layout-stable`
- `operations-state-empty`
- `operations-state-error`
- `operations-state-loading`

## Border And Outline Rules

- Use the production border token set for dark-theme panels: `--ops-border-quiet`, `--ops-border-strong`, `--ops-border-active`, `--ops-border-warning`, and `--ops-panel-bg`.
- Default work panels use the strong outline so boxes remain visible on the dark background without glow effects.
- Blue-silver accent borders are reserved for active, selected, focused, or operator-relevant containers.
- Warning borders are reserved for error, alert, blocked, or warning-relevant containers.
- The same outline rules apply to dashboard, command center, loads, tasks, load boards, tracking, EDI, documents, document templates, and network tabs.

## Panel Structure Rules

- Use the shared panel structure token set: `--ops-panel-radius`, `--ops-panel-padding`, `--ops-panel-header-min-height`, `--ops-panel-title-size`, and `--ops-panel-gap`.
- Repeated work panels use compact radius, consistent padding, equal header rhythm, and proportional titles.
- Panel headers stay dense and work-focused; section wrappers must not become nested card stacks.
- The same panel anatomy applies to dashboard, command center, loads, tasks, load boards, tracking, EDI, documents, document templates, and network tabs.

## Tab And Control Shape Rules

- Use the restrained operational tab treatment token set: `--ops-control-radius`, `--ops-tab-min-height`, `--ops-tab-inline-padding`, and `--ops-tab-active-inset`.
- Operational tabs, saved views, queue filters, and density toggles stay compact and square-edged; do not use oversized pills or decorative rounded blocks.
- Active tabs use the blue-silver underline or inset treatment, not glow-heavy decoration.
- Tab controls must remain keyboard focusable, readable, and horizontally scrollable or wrapped without overlapping adjacent content.

## Icon And Abbreviation Rules

- Icon-only controls are allowed only when the control has an accessible name through `aria-label`, `title`, or visible adjacent label text.
- Module abbreviation badges are reserved for the left navigation rail and compact module identity markers; they do not replace table labels, row action labels, or inspector labels.
- Abbreviations use the approved module code list: `OC`, `SE`, `DB`, `LD`, `TK`, `LB`, `TR`, `LT`, `ED`, `DO`, `DT`, `CU`, `SH`, `AS`, `CA`, `LO`, `RA`, `RP`, `AR`, `FA`, `CP`, `IF`, `FU`, `ST`, `IN`, `CO`, `AU`, `SQ`, `HE`, `MS`, and `CL`.
- Icon-plus-text buttons are reserved for primary or high-risk actions where the text names the command and the icon only supports scanning.
- Random initials must not replace clear labels in toolbars, tabs, tables, modals, inspectors, or empty states.
- Abbreviation badges use the shared `--ops-module-code-width`, `--ops-module-code-height`, and `--ops-module-code-radius` tokens so the navigation rail stays aligned.

## Control State Rules

- Use the shared control state token set: `--ops-control-bg`, `--ops-control-hover-bg`, `--ops-control-active-bg`, `--ops-control-disabled-bg`, `--ops-control-disabled-fg`, `--ops-control-loading-bg`, `--ops-control-success-bg`, `--ops-control-error-bg`, `--ops-control-warning-bg`, and `--ops-control-focus-ring`.
- Buttons, command links, table action links, toolbar actions, inspector actions, filters, and modal controls must share the same normal, hover, active, disabled, loading, focus, success, warning, and error language.
- Disabled controls must include a concise plain-English reason through visible adjacent text, tooltip text, accessible label text, or the inspector action state when the operator needs to know why an action is unavailable.
- Links that perform commands must be styled as buttons. Links that navigate must retain a consistent product link style and never fall back to raw browser purple underline treatment.

## Table Readability Rules

- Use the shared table token set: `--ops-table-row-height`, `--ops-table-header-bg`, `--ops-table-hover-bg`, `--ops-table-selected-bg`, and `--ops-table-focus-ring`.
- Operational tables must use fixed or constrained column widths, sticky headers, horizontal scrolling, and ellipsis for long primary and secondary cell text.
- Row hover, selected, and keyboard focus states must remain visually distinct on the dark theme.
- Inspectors must carry long detail content; table cells should not expand until values collide with adjacent columns.

The visual contract is satisfied only when the source, CSS, tests, and route documentation remain aligned.

## Evidence Links

- The Playwright visual smoke suite is `e2e/operations_smoke.spec.ts`; it must keep checking protected Operations routes for raw links, overlapping text, weak borders, cartoon tabs, hidden controls, broken focus states, layout drift, placeholder copy, and demo-data leakage.
- The production evidence index is `docs/operations-production-evidence-index.md`; visual contract evidence must stay linked there before release.
- Route impact and API impact must stay recorded in `apiroutes.md` whenever a visual contract task changes browser routes, API routes, test coverage, or release evidence.
- Keep this contract concise enough for future agents and developers to follow without redesigning Saber TMS.
