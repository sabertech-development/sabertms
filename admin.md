# Saber Tech Admin Portal Tasks

1. [ ] Build the Saber Tech admin session boundary.
   - Add a dedicated Saber Tech admin session check for the admin portal.
   - Require `sabertech.admin.access` for every admin portal browser route.
   - Keep Saber Tech admin sessions separate from ordinary TMS operator authorization decisions.
   - Deny ordinary users with a generic unavailable state.
   - Add tests for route denial, hidden navigation, and direct-route protection.

2. [ ] Build the Saber Tech lead dashboard.
   - Show all subscribed trial leads to every Saber Tech admin.
   - Include name, email, phone, company, role/title, signup date, trial status, lead status, owner, last contact, next follow-up, and hot-lead state.
   - Support filtering by status, company, owner, signup date, follow-up due, contacted, converted, and do-not-contact.
   - Support stable pagination, sorting, and search.
   - Add tests for all lead list fields, filters, sorting, pagination, permissions, and tenant separation from customer data.

3. [ ] Build the lead detail workspace.
   - Show complete subscriber contact and company information.
   - Show signup source, privacy consent, phone consent, duplicate signup history, trial state, and account usage.
   - Show notes, contact events, follow-up tasks, status changes, and conversion state.
   - Keep the layout dense, dark, professional, and consistent with Saber TMS visual standards.
   - Add tests for complete detail rendering, safe empty states, and restricted field handling.

4. [ ] Add executive contact logging.
   - Let Saber Tech admins record phone calls, emails, meetings, texts, demos, voicemail, and no-answer attempts.
   - Require contacted date/time, contact method, outcome, executive/user who contacted, and note body.
   - Preserve contact events as append-only history.
   - Add audit records for every contact event.
   - Add tests for required fields, event ordering, permissions, and audit creation.

5. [ ] Add lead notes.
   - Let Saber Tech admins add internal notes to a lead.
   - Keep notes internal-only and never visible to trial users.
   - Store note author, timestamp, and body.
   - Redact unsafe content from logs and exports where required.
   - Add tests for note creation, read visibility, audit, and restricted exposure.

6. [ ] Add follow-up scheduling.
   - Let Saber Tech admins set next follow-up date/time, owner, priority, and reminder state.
   - Surface overdue and due-soon follow-ups on the lead dashboard.
   - Support marking follow-ups complete with an outcome.
   - Prevent duplicate active follow-ups unless intentionally confirmed.
   - Add tests for due calculations, owner assignment, duplicate prevention, and status transitions.

7. [ ] Add lead ownership and status workflow.
   - Support statuses such as new, contacted, qualified, demo scheduled, proposal sent, converted, not a fit, and do-not-contact.
   - Let any Saber Tech admin view all leads regardless of owner.
   - Record owner changes and status changes with reason and audit evidence.
   - Prevent do-not-contact leads from receiving new follow-up tasks unless suppression is cleared by an authorized admin.
   - Add tests for workflow transitions, permission checks, and audit history.

8. [ ] Add hot lead scoring.
    - Score leads using signup completion, repeat login, search usage, load creation, document generation, invited users, company information completeness, and executive role/title signals.
    - Show plain English states such as New, Warm, Hot, Active Trial, and Converted.
    - Keep the scoring explainable in the lead detail panel.
    - Avoid exposing internal scoring to trial users.
    - Add tests for scoring inputs, labels, and redaction.

9. [ ] Add lead export.
    - Export lead lists to CSV and Excel-compatible formats.
    - Require export permission, reason, rate limiting, and audit logging.
    - Include contact fields, company fields, workflow status, owner, follow-up state, and hot-lead state.
    - Exclude secrets, passwords, session details, internal audit payloads, and unsafe raw data.
    - Add tests for export formatting, permission denial, rate limiting, and audit records.

10. [ ] Add Saber Tech admin dashboard metrics.
    - Show total leads, new leads, contacted leads, follow-ups due, hot leads, conversions, do-not-contact count, and failed signup count.
    - Support date range filters.
    - Link each metric to the filtered lead list.
    - Keep metrics sourced from real persisted data only.
    - Add tests for metric calculations, filters, and no placeholder data.

11. [ ] Add Saber Tech admin audit trail.
    - Audit admin lead reads, exports, notes, contact events, owner changes, status changes, follow-up changes, and suppression changes.
    - Store actor, route, operation, lead id, correlation id, timestamp, reason, and safe before/after state.
    - Make audit events searchable by lead, actor, route, operation, and date.
    - Prevent audit mutation from the UI.
    - Add tests for audit completeness and immutability.

12. [ ] Add admin portal API routes to apiroutes.md.
    - Document every Saber Tech admin browser route.
    - Document every Saber Tech admin API route, method, permission, request contract, response contract, and stable error body.
    - Document CSRF, idempotency, rate limit, audit, and export requirements.
    - Document that this portal is separate from the TMS Admin section.
    - Add tests or route-document checks to prevent undocumented admin routes from shipping.

13. [ ] Add production smoke coverage.
    - Smoke test Saber Tech admin sign-in.
    - Smoke test lead list, lead detail, note creation, contact event creation, follow-up scheduling, workflow update, and export denial/allow paths.
    - Use environment-provided credentials only.
    - Never store admin credentials in repo.
    - Add the smoke procedure to the production runbook.
