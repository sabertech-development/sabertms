# Enterprise Production Operations Tasks

1. [ ] Add data export governance.
   - Define export permission checks, rate limits, row limits, file formats, audit evidence, retention class, redaction policy, and download expiry.
   - Prevent restricted data from appearing in exports unless explicitly permitted.
   - Record export actor, company, route, filters, selected records, row count, redaction profile, correlation id, and timestamp.
   - Add tests for export permissions, redaction, audit evidence, limits, and retention.

2. [ ] Add operational freeze mode.
   - Add a production switch that pauses risky mutations during incidents while keeping safe read-only work usable.
   - Pause bulk actions, destructive deletes, automated STLoads publish, webhook retry, auto tender decisions, OCR retry, auto dispatch, and auto close.
   - Keep reads, manual review, manual check calls, uploads where safe, task creation where safe, and audit reads available.
   - Add tests for freeze-mode safe actions, blocked actions, operator-safe errors, and audit evidence.

3. [ ] Add customer-safe degradation copy.
   - Define approved operator and customer-safe language for provider outages, stale data, partial failures, retry windows, degraded modules, and recovered services.
   - Ensure copy does not expose SQL, stack traces, credentials, tokens, raw provider payloads, private notes, contact details, coordinates, margin, or cost data.
   - Align UI error states, notifications, exports, and incident status updates with the same language contract.
   - Add tests or docs checks for required degradation states and prohibited terms.

4. [ ] Add migration rollback classification.
   - Classify every migration as reversible, compensating, or forward-only before release.
   - Require restore-point evidence for forward-only migrations and compensating migration evidence when rollback is not direct.
   - Block release when a migration has no rollback classification or no tested recovery path.
   - Add scripts or tests that validate migration classification coverage.

5. [ ] Add production evidence index.
   - Create one index linking readiness review, smoke tests, disaster recovery, recovery drills, incident response, visual contract, accessibility, performance, rollback, migration validation, permissions, exports, and deploy evidence.
   - Include owner, cadence, last verified date, command/script path, route impact, and release blocker status for each evidence item.
   - Keep the index free of credentials, tokens, private notes, raw provider payloads, and restricted customer data.
   - Add tests or docs checks that every required production evidence artifact is linked.

6. [ ] Fix Search export smoke failure.
   - Correct the Search page layout so the inspector panel, date controls, and other overlays never intercept clicks meant for the grid toolbar `Export` button.
   - Confirm the `Export` button calls `/api/search/export` with the active query, scope, filters, selected records, and company-scoped auth context.
   - Preserve the current dark visual contract while making the toolbar, inspector, and filters stable at desktop and narrow widths.
   - Add Playwright coverage proving Search login, query, scope filtering, row selection, inspector actions, saved views, panel toggles, and export all complete without click interception or layout overlap.
   - Record any Search export route changes in `apiroutes.md`.

7. [ ] Add full operations route and button smoke automation.
   - Create a Playwright smoke suite that visits every protected Operations and Network route with mocked authenticated APIs and verifies no blank screens, login loops, WASM panics, uncaught errors, 403/500 responses, placeholder data, or demo leakage outside the demo account.
   - Cover `/operations`, `/search`, `/dashboard`, `/loads`, `/loads/new`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, `/document-templates`, `/customers`, `/shippers`, `/assets`, `/carriers`, and `/locations`.
   - Click every primary route-level control, including refresh, new load, tabs, filters, saved views, inspectors, row selection, exports, bulk-review controls, modal open/close controls, validation actions, create actions, EDI tender actions, tracking actions, document actions, and network record actions.
   - Assert every clickable control either performs the expected request, navigates to the expected route, opens the expected panel/modal, or is disabled with plain-English reason text.
   - Record every API route intercepted, called, or required by the smoke suite in `apiroutes.md`.

8. [ ] Harden the Playwright smoke harness for cold builds.
   - Update the E2E startup flow so cold Rust/WASM builds do not fail from the current 120 second Playwright web server timeout.
   - Add a repeatable local command that warms or builds the frontend before route smoke, then starts the server and fails fast with a plain-English message when the server cannot become ready.
   - Keep smoke tests credential-safe by using mocked auth APIs locally and documented environment-provided credentials only for post-deploy smoke.
   - Add CI and local documentation for running search smoke, full operations smoke, and post-deploy smoke separately.
   - Record the smoke commands and expected evidence artifacts in the production evidence index when that index exists.

9. [ ] Harden box outlines across Operations.
   - Replace weak or inconsistent panel borders with a clearer production border token that remains visible on the dark background.
   - Use a restrained blue-silver accent only for active, selected, focused, or warning-relevant containers.
   - Keep default panels quiet, sharp, and readable without adding heavy glow effects.
   - Verify dashboard, command center, loads, tasks, load boards, tracking, EDI, documents, document templates, and network tabs use the same outline rules.

10. [ ] Standardize panel structure across Operations.
   - Normalize panel radius, padding, header height, title treatment, border color, background color, and spacing.
   - Remove visually random panel sizes and one-off card styles that make the interface feel inconsistent.
   - Keep repeated data panels compact and work-focused rather than oversized or decorative.
   - Add visual smoke checks for consistent panel spacing and no nested card-like section wrappers.

11. [ ] Flatten cartoon-style UI treatments.
   - Reduce oversized pills, heavy rounded tabs, decorative glows, and large playful button shapes where they are not primary actions.
   - Convert module tabs to restrained enterprise tab rows with clear active underline, border, or inset state.
   - Preserve strong contrast and the blue-silver Saber TMS visual identity without making controls look toy-like.
   - Verify all tab rows remain readable, keyboard focusable, and responsive.

12. [ ] Improve table readability and layout discipline.
   - Add fixed or constrained column sizing for operational tables so values do not overlap.
   - Use ellipsis, title text, or inspector detail for long values instead of letting text collide.
   - Add clearer row hover, selected row, focused cell, loading row, empty state, and error row treatments.
   - Verify sticky headers, horizontal scroll, and inspector panels do not cover table controls or selected rows.

13. [ ] Define shared visual states for controls.
   - Standardize normal, hover, active, selected, disabled, loading, focus, error, warning, and success states.
   - Ensure disabled controls include plain-English reason text where the operator needs to know why an action is unavailable.
   - Ensure links that behave like commands are styled as buttons and links that navigate are styled consistently without raw browser-link appearance.
   - Add smoke coverage for route-level buttons, toolbar buttons, tabs, filters, inspectors, and modal controls.

14. [ ] Clean up command center summary cards.
   - Convert command center module totals into a clean responsive grid with equal card sizing and no staggered or overlapping blocks.
   - Show module name, total count, blocker count, and one compact severity indicator with consistent alignment.
   - Keep the cards dense enough for dispatch work and avoid oversized dashboard marketing-style composition.
   - Verify cards resize cleanly on narrow and wide desktop viewports.

15. [ ] Add an Operations visual contract smoke test.
   - Add automated checks for overlapping text, hidden controls, raw unstyled links, cartoon tabs, weak borders, broken focus states, and layout-shifting panels.
   - Run the checks across Operations, Search, Dashboard, Loads, New Load, Tasks, Load Boards, Tracking, EDI, Documents, Document Templates, Customers, Shippers, Assets, Carriers, and Locations.
   - Include screenshot evidence for representative desktop and narrow viewports.
   - Fail the smoke when demo data appears outside the approved demo account or when placeholder copy appears in production routes.

16. [ ] Document the Saber TMS visual contract.
   - Define approved dark palette, blue-silver accents, border tokens, table states, tab states, button states, typography scale, density rules, and spacing rules.
   - Document what is prohibited: raw links for commands, overlapping table text, weak invisible borders, decorative blobs, nested cards, toy-like pills, placeholder data, and verbose explanatory UI copy.
   - Link the visual contract to the Playwright visual smoke suite and production evidence index.
   - Keep the contract concise enough for future agents and developers to follow without redesigning the product.

17. [ ] Add responsive density rules.
   - Define desktop, laptop, narrow desktop, and mobile-adjacent spacing rules for Operations pages.
   - Specify table density, toolbar wrapping, inspector behavior, side-rail interaction, panel grids, and minimum usable widths.
   - Prevent controls, tabs, tables, banners, and inspectors from overlapping or creating unusable horizontal scroll.
   - Add visual smoke coverage for representative wide, laptop, and narrow viewport sizes.

18. [ ] Add dark-theme accessibility contrast pass.
   - Verify text, muted text, borders, focus rings, disabled states, selected states, warning states, and error states meet practical contrast expectations on the dark theme.
   - Strengthen low-contrast borders and secondary text without making the interface visually noisy.
   - Ensure keyboard focus is visible on every interactive control.
   - Add automated or documented accessibility checks for the main Operations routes.

19. [ ] Add operator action timing feedback.
   - Ensure every meaningful button has immediate feedback for clicked, pending, saved, failed, retry available, and blocked states.
   - Prevent double-submit on create, validate, export, retry, publish, accept, reject, assign, upload, and bulk actions.
   - Keep feedback short and plain-English with no raw route names or internal enum codes.
   - Add tests for loading states, disabled states, duplicate-click prevention, and failure recovery.

20. [ ] Standardize empty, loading, error, degraded, and unauthorized states.
   - Use one consistent production treatment for no records, loading data, provider degraded, request failed, unauthorized, and partially available data.
   - Remove placeholder-feeling copy and replace it with concise operator-safe next steps where needed.
   - Ensure the same state components work in tables, inspectors, panels, modals, and route pages.
   - Add smoke coverage proving all major routes render these states without layout breakage.

21. [ ] Add print and export visual sanity checks.
   - Verify exports, downloaded reports, document previews, and printable views use appropriate production styling instead of accidentally inheriting dark UI chrome.
   - Confirm exported content has readable contrast, sane spacing, correct company identity, and no restricted fields.
   - Keep export UI controls separate from exported document styling.
   - Add tests or documented checks for export and print output paths.

22. [ ] Standardize icon and abbreviation usage.
   - Define when to use icons, initials, text labels, icon-plus-text buttons, and badges across navigation, tables, tabs, and toolbars.
   - Remove random icon-like boxes or initials where they reduce clarity.
   - Ensure icons are restrained, consistent, accessible, and paired with tooltips or labels when meaning is not obvious.
   - Add visual smoke checks for navigation, route actions, row actions, and modal controls.

23. [ ] Add production copy cleanup pass.
   - Remove raw route names, raw error codes, internal enum names, placeholder labels, verbose helper copy, and engineering-only language from visible UI.
   - Use short plain-English labels that match dispatcher, tracking, billing, document, and network workflows.
   - Keep technical details behind explicit details panels only when they are useful for support.
   - Add copy checks for Operations, Search, Dashboard, Loads, New Load, Tasks, Load Boards, Tracking, EDI, Documents, Document Templates, Customers, Shippers, Assets, Carriers, and Locations.

24. [ ] Add visual regression baselines.
   - Capture baseline screenshots for key Operations and Network routes at approved viewport sizes.
   - Store the baselines and update process in a repeatable test workflow.
   - Fail regression checks when panels overlap, borders disappear, tabs become cartoon-like, raw links appear, tables collide, or visual density drifts.
   - Link visual regression evidence to the production evidence index when that index exists.
