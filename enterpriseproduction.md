# Enterprise Production Operations Tasks

1. [ ] Add New Load document readiness panel design.
   - Replace the large empty textarea with a compact generated-document table.
   - Use columns `Document`, `Source`, `Status`, `Last updated`, and `Actions`.
   - Keep the current dark visual contract, bolder outlines, dense professional spacing, stable row heights, and no card-in-card layout.
   - Disable unavailable actions with a concise plain-English reason instead of hiding required workflow context.
   - Verify the panel scrolls correctly on narrow and desktop viewports without text overlap.
   - Add frontend tests or smoke checks for the document panel states.

2. [ ] Create Saber Tech administrative center route shell.
   - Add a Saber Tech-only admin route at `/admin` or `/saber-admin` that is not shown to ordinary customer, carrier, or trial users.
   - Add left-navigation placement only for internal Saber Tech users with an explicit internal admin permission.
   - Show an administrative dashboard for registrations, trial accounts, companies, users, lead status, and system health.
   - Use the existing SABER TMS visual contract with a professional operations-console layout, not a marketing CRM screen.
   - Add tests proving non-admin users cannot see, navigate to, or infer the admin center.
   - Record browser route and API route ownership in `apiroutes.md`.

3. [ ] Add trial registration lead capture.
   - Persist every self-registration lead with name, email, phone, company name, role/title, signup timestamp, source route, consent flags, trial status, and company/user ids when created.
   - Normalize email and phone values for search while preserving the submitted display values.
   - Store lead records in company-safe administrative tables that are visible only to Saber Tech internal admins.
   - Prevent duplicate leads from overwriting history; link repeated signups by normalized email, phone, and company when safe.
   - Add tests for lead creation, duplicate handling, validation, consent storage, and tenant isolation.
   - Record lead capture routes and data model in `apiroutes.md`.

4. [ ] Add Saber Tech lead list and lead detail views.
   - Show registered trial leads with name, email, phone, company, role/title, signup time, trial status, last login, account status, and lead owner.
   - Add filters for new leads, active trials, expired trials, converted accounts, contacted leads, uncontacted leads, company, date range, and lead owner.
   - Add a lead detail inspector with safe activity timeline, registration metadata, trial usage summary, notes, follow-up tasks, and conversion state.
   - Avoid demo data, placeholder records, fake names, raw ids, and verbose lead-scoring language.
   - Add tests for list filters, detail authorization, empty states, and redaction.
   - Record lead list and detail APIs in `apiroutes.md`.

5. [ ] Add lead follow-up workflow.
   - Allow Saber Tech admins to assign lead owner, set lead status, add follow-up date, add internal notes, and mark contacted or converted.
   - Require a reason for disqualification, deletion, suppression, export, and owner reassignment.
   - Add safe task creation for follow-up work without exposing lead data to customer-company users.
   - Audit every lead workflow mutation with before and after values, actor, timestamp, reason, route, and correlation id.
   - Add tests for workflow transitions, permission denial, audit redaction, and follow-up task creation.
   - Record lead workflow routes in `apiroutes.md`.

6. [ ] Add trial account usage summary for hot-lead prioritization.
   - Summarize non-sensitive trial usage such as account created, last login, modules visited, load created count, document generated count, search use, and invite count.
   - Do not expose customer private notes, load financials, margin, credentials, tokens, private documents, precise coordinates, or restricted operational data in the admin lead view.
   - Show clear hot-lead signals such as active trial, invited users, created first load, generated first document, and repeated logins.
   - Keep scoring explainable and rule-based until there is a documented model and consent policy.
   - Add tests for usage aggregation, restricted-field redaction, and internal-admin-only visibility.
   - Record usage summary APIs and privacy limits in `apiroutes.md`.

7. [ ] Add Saber Tech lead export controls.
   - Export lead lists to CSV and Excel for internal Saber Tech admins only.
   - Include export columns for name, email, phone, company, role/title, signup timestamp, trial status, lead owner, follow-up date, and safe usage summary.
   - Exclude credentials, passwords, cookies, tokens, internal audit payloads, customer private notes, operational financials, and restricted tenant data.
   - Audit every export with actor, filters, row count, reason, timestamp, and correlation id.
   - Add tests for export permission, redaction, filename formatting, headers, and empty exports.
   - Record lead export behavior in `apiroutes.md`.

8. [ ] Add administrative privacy and consent controls.
   - Show registration consent state, marketing contact permission, phone contact permission, and privacy policy version on each lead.
   - Allow suppression or do-not-contact marking with required reason and audit evidence.
   - Enforce suppression in lead exports, follow-up tasks, and future notification workflows.
   - Add data retention rules for abandoned trial leads, converted customers, suppressed leads, and deleted accounts.
   - Add tests for suppression, retention classification, export exclusion, and permission boundaries.
   - Record administrative privacy rules in `apiroutes.md`.

9. [ ] Add Saber Tech admin center security boundary.
   - Create explicit permissions for internal admin access, lead read, lead update, lead export, impersonation, suppression, and system health.
   - Ensure customer-company admins, trial users, carrier users, and ordinary operators cannot access Saber Tech lead or admin APIs.
   - Add backend enforcement on every admin route instead of relying on hidden frontend navigation.
   - Add rate limiting, CSRF, idempotency for mutations, and audit logging for all admin center changes.
   - Add tests for forbidden access, cross-company isolation, direct-route access, export denial, and mutation denial.
   - Record the admin security boundary in `apiroutes.md`.

10. [ ] Add Saber Tech admin center operational health widgets.
   - Show registration volume, trial activation count, failed signup count, auth failure count, conversion count, and recent deployment state.
   - Link health widgets to sanitized logs or route summaries without exposing secrets, database URLs, tokens, cookies, or private tenant data.
   - Add clear empty states and degraded states for unavailable metrics.
   - Add tests for metric permissions, empty metrics, and degraded metric responses.
   - Record admin health APIs in `apiroutes.md`.

11. [ ] Add admin center production smoke coverage.
   - Smoke test internal admin login, admin navigation, lead list, lead detail, lead update, export, suppression, and forbidden access for a non-admin user.
   - Verify browser console has no panics, failed-resource loops, raw 403 spam, or auth redirect loops.
   - Verify all admin center buttons and tabs have implemented routes or are disabled with clear reason.
   - Verify no demo or placeholder lead data appears in production accounts unless explicitly seeded for an internal demo account.
   - Record smoke test commands, browser checks, and release blockers in `apiroutes.md`.