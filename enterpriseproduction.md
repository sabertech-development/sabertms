# Enterprise Production Operations Tasks

1. [ ] Add Operations panel export controls.
   - Add visible, professional export controls to `/operations` for the command center and supported export datasets.
   - Wire controls to the production export API with disabled, pending, success, and failure states.
   - Keep controls consistent with the current dark Operations visual contract.
   - Prevent raw browser-link styling and avoid verbose helper copy.
   - Add smoke coverage proving the export controls are reachable, permission-aware, and do not break layout.
   - Record all UI-facing export routes in `apiroutes.md`.

2. [ ] Surface required Operations subroute workflows in the panel.
   - Decide which existing Operations API families must be operator-visible in `/operations`: exceptions, saved views, SLA rules, reason codes, handoffs, supervisor reviews, data quality, legal holds, activity, observability, bulk review, audit, and exports.
   - Add panel controls, drawers, modals, or inspector actions for the required workflows.
   - Keep admin/governance-only routes hidden unless the signed-in role is allowed to use them.
   - Ensure every visible action is backed by a working API call, permission state, idempotency where required, and plain-English error handling.
   - Add route/button smoke coverage for every newly surfaced workflow.
   - Update `apiroutes.md` with any route or UI contract changes.

3. [ ] Repair Operations visual regression baselines.
   - Investigate the current `operations-customers-desktop.png` baseline failure where expected height is `987px` and received height is `1306px`.
   - Confirm whether the Customers route layout change is intentional and production-ready.
   - If intentional, update the approved visual baseline through the documented workflow.
   - If not intentional, fix the layout so the route matches the approved Operations visual contract.
   - Verify `npm run test:e2e:visual-regression -- --reporter=line` passes.

4. [ ] Run and record the final Operations production evidence pass.
   - Verify `powershell -ExecutionPolicy Bypass -File scripts/operations-production-smoke-check.ps1` passes.
   - Verify `npm run test:e2e:operations -- --reporter=line` passes.
   - Verify `powershell -ExecutionPolicy Bypass -File scripts/operations-permission-regression-check.ps1` passes.
   - Verify `powershell -ExecutionPolicy Bypass -File scripts/operations-performance-budget-check.ps1` passes.
   - Verify `powershell -ExecutionPolicy Bypass -File scripts/operations-production-readiness-check.ps1` passes.
   - Verify all Operations routes and exports listed in `apiroutes.md` match implemented code.

5. [ ] Add authenticated post-deploy Operations smoke coverage.
   - Create or update a credential-safe post-deploy smoke runner for the live Code Engine Operations section.
   - Use only environment-provided credentials, cookies, or tokens; do not store secrets in repo.
   - Verify `/operations` loads after authentication and does not redirect back to sign-in.
   - Verify live `GET /api/operations/command-center` and `GET /api/operations/preferences` return expected authenticated responses.
   - Verify any export, audit, activity, or admin smoke calls use a non-destructive test account or read-only checks.
   - Record the post-deploy smoke route contract and command in `apiroutes.md`.

6. [ ] Validate Operations export content.
   - Verify exported row order is deterministic and matches the selected Operations sort/filter state.
   - Verify column names are stable, human-readable, and documented for each export dataset.
   - Verify redaction removes restricted fields for non-admin users and preserves permitted fields for admin/export roles.
   - Verify date/time values, status labels, money values, empty fields, and boolean fields are formatted consistently.
   - Verify empty-state exports produce a valid file with headers and no fake rows.
   - Add automated tests for export content formatting and redaction.
   - Record export column and redaction behavior in `apiroutes.md`.

7. [ ] Validate browser download behavior for Operations exports.
   - Verify Chrome and Edge download CSV, Excel, and PDF outputs with correct filenames.
   - Verify content types and `Content-Disposition` headers are correct for every supported export format.
   - Verify downloads are not blocked by popup behavior or raw-link navigation.
   - Verify failed downloads show plain-English retryable error states.
   - Add Playwright coverage for download events and filename/content-type assertions where practical.
   - Record browser download behavior in `apiroutes.md`.

8. [ ] Harden role-based Operations UI visibility.
   - Verify export, admin, bulk review, audit, retention, legal hold, saved view, SLA, reason code, handoff, supervisor review, and data-quality controls are hidden or disabled correctly by role.
   - Verify backend permission denials match frontend disabled or hidden states.
   - Verify disabled controls expose a concise reason when the operator needs to know why an action is unavailable.
   - Verify denied users cannot infer restricted fields from labels, counts, disabled states, exports, or inspector details.
   - Add role-based UI smoke or component coverage for permitted, denied, and admin users.
   - Update `apiroutes.md` with role visibility expectations for the Operations panel.

9. [ ] Validate empty production account Operations behavior.
   - Register or simulate a non-demo company with no seeded operational records.
   - Verify `/operations` shows true empty states across command center, module summary, table, filters, and inspector.
   - Verify no demo data, placeholder records, fake customers, fake loads, fake carriers, or generated business rows appear.
   - Verify empty states are concise, operator-safe, and do not expose internal routes or enum codes.
   - Add smoke coverage for empty production account behavior.
   - Record the empty-account contract in `apiroutes.md`.

10. [ ] Add large-data Operations scroll and interaction coverage.
   - Seed or mock high-row-count Operations command-center data across multiple modules.
   - Verify table scrolling, sticky headers, horizontal scroll, cell ellipsis, selected-row state, and inspector selection remain stable.
   - Verify filters, queue tabs, sort, refresh, and next-page behavior still work under high row counts.
   - Verify there is no page-level horizontal overflow beyond route-owned scroll containers.
   - Add desktop and narrow viewport coverage for the high-row-count state.
   - Record high-volume UI expectations in `apiroutes.md`.

11. [ ] Add an Operations route documentation drift gate.
   - Add a script or test that inventories implemented `/api/operations/*` backend routes.
   - Compare implemented routes against `apiroutes.md`.
   - Fail when an implemented Operations route is missing from docs or a documented Operations route is no longer implemented.
   - Include method, path, route family, and planned-versus-implemented status in the comparison.
   - Wire the drift gate into the Operations production readiness script.
   - Document the drift gate command in `apiroutes.md`.

12. [ ] Review all Operations error copy.
   - Audit Operations UI and API failure paths for plain-English operator-safe language.
   - Remove raw SQL, stack traces, internal enum codes, private route names, restricted IDs, credentials, tokens, database URLs, provider payloads, private notes, margin, cost, and precise coordinate leakage.
   - Verify admin audit views can still access appropriate technical evidence when permission allows it.
   - Add tests or smoke assertions for auth failure, permission denial, database unavailable, export failure, rate limit, validation failure, and provider-degraded states.
   - Record the Operations error-copy contract in `apiroutes.md`.

13. [ ] Record accepted Operations release gaps.
   - Add a concise accepted-gaps section to the Operations production evidence package.
   - List any intentionally deferred Operations scope, such as unsupported export formats or admin-only subroutes not surfaced in the panel.
   - Include owner, reason, user impact, risk level, mitigation, and follow-up target for each accepted gap.
   - Block release when an accepted gap lacks an owner, mitigation, or approval.
   - Record the accepted-gaps policy in `apiroutes.md`.

14. [ ] Verify Operations rollback smoke after deploy.
   - Capture the active Code Engine revision, image tag, and image digest before deploy.
   - Verify the previous deployable revision or image can still be identified after deploy.
   - Run a non-destructive rollback-readiness smoke covering `/operations`, `GET /api/auth/session`, and `GET /api/operations/command-center`.
   - Confirm rollback evidence does not expose credentials, tokens, database URLs, private notes, margin, cost, or restricted customer data.
   - Record the rollback smoke command and evidence requirements in `apiroutes.md`.

15. [ ] Add live Code Engine log review to Operations release signoff.
   - After post-deploy Operations smoke, inspect Code Engine app logs for WASM panics, backend panics, 500s, auth loops, migration errors, export failures, and route permission failures.
   - Confirm any expected 401 or 403 checks are intentional and not repeated client-side loops.
   - Capture only sanitized log evidence with no credentials, cookies, tokens, database URLs, or restricted payloads.
   - Block release when live logs show unresolved Operations panics, repeated 500s, migration failures, or export failures.
   - Record the log-review command and release-blocking conditions in `apiroutes.md`.

16. [ ] Add live browser-console Operations check.
   - Open the deployed `/operations` page in an authenticated browser session.
   - Confirm there are no uncaught browser errors, WASM panics, disposed-signal errors, failed-resource loops, raw 403 spam, or auth redirect loops.
   - Exercise refresh, queue tabs, filters, sort preference, row selection, inspector rendering, and export controls where available.
   - Capture sanitized console evidence and screenshots without credentials, cookies, tokens, private notes, margin, cost, or restricted customer data.
   - Record the browser-console check command or procedure in `apiroutes.md`.

17. [ ] Record Operations migration dry-run evidence.
   - Verify the database migration path from the current deployed revision to the candidate revision before production deploy.
   - Confirm all Operations-owned migrations are ordered, classified, manifest-verified, and compatible with the deployed application revision.
   - Confirm forward-only or compensating migrations have restore-point or recovery evidence.
   - Confirm startup migration behavior matches the configured `RUN_MIGRATIONS` and `DATABASE_SCHEMA` settings.
   - Block release when the dry run reveals ordering drift, missing rollback classification, manifest mismatch, incompatible schema changes, or unsafe startup settings.
   - Record the migration dry-run evidence requirements in `apiroutes.md`.
