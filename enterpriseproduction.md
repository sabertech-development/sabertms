# Enterprise Production Operations Tasks

1. [ ] Add an Operations route documentation drift gate.
   - Add a script or test that inventories implemented `/api/operations/*` backend routes.
   - Compare implemented routes against `apiroutes.md`.
   - Fail when an implemented Operations route is missing from docs or a documented Operations route is no longer implemented.
   - Include method, path, route family, and planned-versus-implemented status in the comparison.
   - Wire the drift gate into the Operations production readiness script.
   - Document the drift gate command in `apiroutes.md`.

2. [ ] Review all Operations error copy.
   - Audit Operations UI and API failure paths for plain-English operator-safe language.
   - Remove raw SQL, stack traces, internal enum codes, private route names, restricted IDs, credentials, tokens, database URLs, provider payloads, private notes, margin, cost, and precise coordinate leakage.
   - Verify admin audit views can still access appropriate technical evidence when permission allows it.
   - Add tests or smoke assertions for auth failure, permission denial, database unavailable, export failure, rate limit, validation failure, and provider-degraded states.
   - Record the Operations error-copy contract in `apiroutes.md`.

3. [ ] Record accepted Operations release gaps.
   - Add a concise accepted-gaps section to the Operations production evidence package.
   - List any intentionally deferred Operations scope, such as unsupported export formats or admin-only subroutes not surfaced in the panel.
   - Include owner, reason, user impact, risk level, mitigation, and follow-up target for each accepted gap.
   - Block release when an accepted gap lacks an owner, mitigation, or approval.
   - Record the accepted-gaps policy in `apiroutes.md`.

4. [ ] Verify Operations rollback smoke after deploy.
   - Capture the active Code Engine revision, image tag, and image digest before deploy.
   - Verify the previous deployable revision or image can still be identified after deploy.
   - Run a non-destructive rollback-readiness smoke covering `/operations`, `GET /api/auth/session`, and `GET /api/operations/command-center`.
   - Confirm rollback evidence does not expose credentials, tokens, database URLs, private notes, margin, cost, or restricted customer data.
   - Record the rollback smoke command and evidence requirements in `apiroutes.md`.

5. [ ] Add live Code Engine log review to Operations release signoff.
   - After post-deploy Operations smoke, inspect Code Engine app logs for WASM panics, backend panics, 500s, auth loops, migration errors, export failures, and route permission failures.
   - Confirm any expected 401 or 403 checks are intentional and not repeated client-side loops.
   - Capture only sanitized log evidence with no credentials, cookies, tokens, database URLs, or restricted payloads.
   - Block release when live logs show unresolved Operations panics, repeated 500s, migration failures, or export failures.
   - Record the log-review command and release-blocking conditions in `apiroutes.md`.

6. [ ] Add live browser-console Operations check.
   - Open the deployed `/operations` page in an authenticated browser session.
   - Confirm there are no uncaught browser errors, WASM panics, disposed-signal errors, failed-resource loops, raw 403 spam, or auth redirect loops.
   - Exercise refresh, queue tabs, filters, sort preference, row selection, inspector rendering, and export controls where available.
   - Capture sanitized console evidence and screenshots without credentials, cookies, tokens, private notes, margin, cost, or restricted customer data.
   - Record the browser-console check command or procedure in `apiroutes.md`.

7. [ ] Record Operations migration dry-run evidence.
   - Verify the database migration path from the current deployed revision to the candidate revision before production deploy.
   - Confirm all Operations-owned migrations are ordered, classified, manifest-verified, and compatible with the deployed application revision.
   - Confirm forward-only or compensating migrations have restore-point or recovery evidence.
   - Confirm startup migration behavior matches the configured `RUN_MIGRATIONS` and `DATABASE_SCHEMA` settings.
   - Block release when the dry run reveals ordering drift, missing rollback classification, manifest mismatch, incompatible schema changes, or unsafe startup settings.
   - Record the migration dry-run evidence requirements in `apiroutes.md`.

8. [ ] Replace New Load document upload behavior with generated document workflow.
   - Remove the document-upload-before-create language and controls from the New Load Documents section.
   - Show generated document rows for BOL, rate confirmation, customer confirmation, POD, invoice packet, and any customer-required document templates.
   - Derive each document status from New Load form completion, template availability, customer rules, carrier assignment, financial readiness, and load lifecycle state.
   - Use plain-English states only: `Waiting on customer`, `Waiting on carrier`, `Waiting on stops`, `Ready`, `Generated`, `Needs review`, `Available after delivery`, and `Available after billing review`.
   - Add tests proving raw document codes, upload-only language, placeholder rows, and fake document data do not appear in New Load.
   - Record the New Load generated-document contract in `apiroutes.md`.

9. [ ] Add New Load document preview generation.
   - Add preview actions for generated BOL, rate confirmation, customer confirmation, POD, and invoice packet records.
   - Generate previews from current New Load form state without requiring the load to be created.
   - Persist preview metadata in the current draft session without creating final documents until the operator chooses generate or create.
   - Redact financial values, private notes, internal audit fields, and restricted customer data from previews unless the user has permission.
   - Add tests for draft preview generation, permission redaction, missing-template behavior, and stale draft updates.
   - Record preview routes, draft state, and redaction rules in `apiroutes.md`.

10. [ ] Add New Load document generation and save behavior.
   - Generate selected documents from the completed New Load record during create or after create.
   - Save generated document records to the load document library and make them visible in the Documents tab.
   - Link each generated document to load id, customer id, carrier id when present, template id, generated version, creator, timestamp, source fields, and audit reference.
   - Prevent duplicate generated documents unless the operator creates a new version with a reason.
   - Add tests for generated document persistence, versioning, duplicate prevention, tenant isolation, and Documents-tab visibility.
   - Record document generation routes and persistence behavior in `apiroutes.md`.

11. [ ] Add New Load document export controls.
   - Add per-document export actions for PDF and supported office formats where templates allow them.
   - Add a generated-document packet export for all ready load creation documents.
   - Use stable filenames with load number, customer name or safe customer slug, document type, version, and generation timestamp.
   - Verify export content types, download headers, redaction, page layout, and empty-state behavior.
   - Add tests for PDF export, packet export, permission denial, and filename formatting.
   - Record export routes, formats, and headers in `apiroutes.md`.

12. [ ] Add New Load generated document audit trail.
   - Audit preview, generate, regenerate, export, send, discard, and template-missing events.
   - Include actor, company, route, load draft id or load id, document type, template id, version, changed source fields, reason, timestamp, and correlation id.
   - Do not write full document bodies, credentials, cookies, private notes, restricted customer data, margin, or internal cost into audit payloads.
   - Expose safe document history to permitted operators in New Load and the Documents tab.
   - Add tests for audit payload redaction and permission-gated document history.
   - Record generated-document audit behavior in `apiroutes.md`.

13. [ ] Add New Load document readiness panel design.
   - Replace the large empty textarea with a compact generated-document table.
   - Use columns `Document`, `Source`, `Status`, `Last updated`, and `Actions`.
   - Keep the current dark visual contract, bolder outlines, dense professional spacing, stable row heights, and no card-in-card layout.
   - Disable unavailable actions with a concise plain-English reason instead of hiding required workflow context.
   - Verify the panel scrolls correctly on narrow and desktop viewports without text overlap.
   - Add frontend tests or smoke checks for the document panel states.

14. [ ] Create Saber Tech administrative center route shell.
   - Add a Saber Tech-only admin route at `/admin` or `/saber-admin` that is not shown to ordinary customer, carrier, or trial users.
   - Add left-navigation placement only for internal Saber Tech users with an explicit internal admin permission.
   - Show an administrative dashboard for registrations, trial accounts, companies, users, lead status, and system health.
   - Use the existing SABER TMS visual contract with a professional operations-console layout, not a marketing CRM screen.
   - Add tests proving non-admin users cannot see, navigate to, or infer the admin center.
   - Record browser route and API route ownership in `apiroutes.md`.

15. [ ] Add trial registration lead capture.
   - Persist every self-registration lead with name, email, phone, company name, role/title, signup timestamp, source route, consent flags, trial status, and company/user ids when created.
   - Normalize email and phone values for search while preserving the submitted display values.
   - Store lead records in company-safe administrative tables that are visible only to Saber Tech internal admins.
   - Prevent duplicate leads from overwriting history; link repeated signups by normalized email, phone, and company when safe.
   - Add tests for lead creation, duplicate handling, validation, consent storage, and tenant isolation.
   - Record lead capture routes and data model in `apiroutes.md`.

16. [ ] Add Saber Tech lead list and lead detail views.
   - Show registered trial leads with name, email, phone, company, role/title, signup time, trial status, last login, account status, and lead owner.
   - Add filters for new leads, active trials, expired trials, converted accounts, contacted leads, uncontacted leads, company, date range, and lead owner.
   - Add a lead detail inspector with safe activity timeline, registration metadata, trial usage summary, notes, follow-up tasks, and conversion state.
   - Avoid demo data, placeholder records, fake names, raw ids, and verbose lead-scoring language.
   - Add tests for list filters, detail authorization, empty states, and redaction.
   - Record lead list and detail APIs in `apiroutes.md`.

17. [ ] Add lead follow-up workflow.
   - Allow Saber Tech admins to assign lead owner, set lead status, add follow-up date, add internal notes, and mark contacted or converted.
   - Require a reason for disqualification, deletion, suppression, export, and owner reassignment.
   - Add safe task creation for follow-up work without exposing lead data to customer-company users.
   - Audit every lead workflow mutation with before and after values, actor, timestamp, reason, route, and correlation id.
   - Add tests for workflow transitions, permission denial, audit redaction, and follow-up task creation.
   - Record lead workflow routes in `apiroutes.md`.

18. [ ] Add trial account usage summary for hot-lead prioritization.
   - Summarize non-sensitive trial usage such as account created, last login, modules visited, load created count, document generated count, search use, and invite count.
   - Do not expose customer private notes, load financials, margin, credentials, tokens, private documents, precise coordinates, or restricted operational data in the admin lead view.
   - Show clear hot-lead signals such as active trial, invited users, created first load, generated first document, and repeated logins.
   - Keep scoring explainable and rule-based until there is a documented model and consent policy.
   - Add tests for usage aggregation, restricted-field redaction, and internal-admin-only visibility.
   - Record usage summary APIs and privacy limits in `apiroutes.md`.

19. [ ] Add Saber Tech lead export controls.
   - Export lead lists to CSV and Excel for internal Saber Tech admins only.
   - Include export columns for name, email, phone, company, role/title, signup timestamp, trial status, lead owner, follow-up date, and safe usage summary.
   - Exclude credentials, passwords, cookies, tokens, internal audit payloads, customer private notes, operational financials, and restricted tenant data.
   - Audit every export with actor, filters, row count, reason, timestamp, and correlation id.
   - Add tests for export permission, redaction, filename formatting, headers, and empty exports.
   - Record lead export behavior in `apiroutes.md`.

20. [ ] Add administrative privacy and consent controls.
   - Show registration consent state, marketing contact permission, phone contact permission, and privacy policy version on each lead.
   - Allow suppression or do-not-contact marking with required reason and audit evidence.
   - Enforce suppression in lead exports, follow-up tasks, and future notification workflows.
   - Add data retention rules for abandoned trial leads, converted customers, suppressed leads, and deleted accounts.
   - Add tests for suppression, retention classification, export exclusion, and permission boundaries.
   - Record administrative privacy rules in `apiroutes.md`.

21. [ ] Add Saber Tech admin center security boundary.
   - Create explicit permissions for internal admin access, lead read, lead update, lead export, impersonation, suppression, and system health.
   - Ensure customer-company admins, trial users, carrier users, and ordinary operators cannot access Saber Tech lead or admin APIs.
   - Add backend enforcement on every admin route instead of relying on hidden frontend navigation.
   - Add rate limiting, CSRF, idempotency for mutations, and audit logging for all admin center changes.
   - Add tests for forbidden access, cross-company isolation, direct-route access, export denial, and mutation denial.
   - Record the admin security boundary in `apiroutes.md`.

22. [ ] Add Saber Tech admin center operational health widgets.
   - Show registration volume, trial activation count, failed signup count, auth failure count, conversion count, and recent deployment state.
   - Link health widgets to sanitized logs or route summaries without exposing secrets, database URLs, tokens, cookies, or private tenant data.
   - Add clear empty states and degraded states for unavailable metrics.
   - Add tests for metric permissions, empty metrics, and degraded metric responses.
   - Record admin health APIs in `apiroutes.md`.

23. [ ] Add admin center production smoke coverage.
   - Smoke test internal admin login, admin navigation, lead list, lead detail, lead update, export, suppression, and forbidden access for a non-admin user.
   - Verify browser console has no panics, failed-resource loops, raw 403 spam, or auth redirect loops.
   - Verify all admin center buttons and tabs have implemented routes or are disabled with clear reason.
   - Verify no demo or placeholder lead data appears in production accounts unless explicitly seeded for an internal demo account.
   - Record smoke test commands, browser checks, and release blockers in `apiroutes.md`.
