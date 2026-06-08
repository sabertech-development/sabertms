# Saber Tech Admin Portal Tasks

## Direction

The Saber Tech admin portal is a separate internal lead desk for Saber Tech employees. It is not the TMS Admin section, not an operator workspace, and not a full CRM suite. The only purpose is to see free-trial signups, understand who they are, record outreach, schedule follow-up, and track conversion state.

The portal may be launched from the TMS sign-in experience or an authorized TMS link, but once a Saber Tech executive signs in, the TMS shell must not render. No left TMS navigation rail, no Operations/Finance/Admin menu, no New Load action, no load-board workflow chrome, and no customer-company workspace branding should appear in the Saber Tech admin portal.

Keep the UI simple:

- Top bar: Saber Tech Admin, current admin user, sign out.
- Primary view: lead list with filters for New, Contacted, Follow-up due, Hot, Converted, Do not contact.
- Right detail panel: contact information, company information, trial status, recent activity, notes, contact history, next follow-up.
- Primary actions: Log contact, Add note, Set follow-up, Change status, Assign owner, Export.
- Data policy: show only signup and outreach data needed for Saber Tech sales follow-up; do not expose TMS operational data unless it is summarized as trial usage.

## Tasks

1. [ ] Add the simple Saber Tech lead desk layout.
   - Create a compact admin top bar with Saber Tech Admin, signed-in admin identity, and sign out.
   - Show a lead list as the main work surface.
   - Show a right-side lead detail panel with contact information, company information, trial state, activity, notes, contact history, and follow-up state.
   - Keep the visual contract dark, professional, dense, and readable.
   - Add tests for empty, loading, forbidden, and selected-lead states without placeholder data.

2. [ ] Add lead notes.
   - Let Saber Tech admins add internal notes to a lead.
   - Keep notes internal-only and never visible to trial users.
   - Store note author, timestamp, and body.
   - Redact unsafe content from logs and exports where required.
   - Add tests for note creation, read visibility, audit, and restricted exposure.

3. [ ] Add follow-up scheduling.
   - Let Saber Tech admins set next follow-up date/time, owner, priority, and reminder state.
   - Surface overdue and due-soon follow-ups on the lead dashboard.
   - Support marking follow-ups complete with an outcome.
   - Prevent duplicate active follow-ups unless intentionally confirmed.
   - Add tests for due calculations, owner assignment, duplicate prevention, and status transitions.

4. [ ] Add lead ownership and status workflow.
   - Support statuses such as new, contacted, qualified, demo scheduled, proposal sent, converted, not a fit, and do-not-contact.
   - Let any Saber Tech admin view all leads regardless of owner.
   - Record owner changes and status changes with reason and audit evidence.
   - Prevent do-not-contact leads from receiving new follow-up tasks unless suppression is cleared by an authorized admin.
   - Add tests for workflow transitions, permission checks, and audit history.

5. [ ] Add hot lead scoring.
    - Score leads using signup completion, repeat login, search usage, load creation, document generation, invited users, company information completeness, and executive role/title signals.
    - Show plain English states such as New, Warm, Hot, Active Trial, and Converted.
    - Keep the scoring explainable in the lead detail panel.
    - Avoid exposing internal scoring to trial users.
    - Add tests for scoring inputs, labels, and redaction.

6. [ ] Add lead export.
    - Export lead lists to CSV and Excel-compatible formats.
    - Require export permission, reason, rate limiting, and audit logging.
    - Include contact fields, company fields, workflow status, owner, follow-up state, and hot-lead state.
    - Exclude secrets, passwords, session details, internal audit payloads, and unsafe raw data.
    - Add tests for export formatting, permission denial, rate limiting, and audit records.

7. [ ] Add Saber Tech admin dashboard metrics.
    - Show total leads, new leads, contacted leads, follow-ups due, hot leads, conversions, do-not-contact count, and failed signup count.
    - Support date range filters.
    - Link each metric to the filtered lead list.
    - Keep metrics sourced from real persisted data only.
    - Add tests for metric calculations, filters, and no placeholder data.

8. [ ] Add Saber Tech admin audit trail.
    - Audit admin lead reads, exports, notes, contact events, owner changes, status changes, follow-up changes, and suppression changes.
    - Store actor, route, operation, lead id, correlation id, timestamp, reason, and safe before/after state.
    - Make audit events searchable by lead, actor, route, operation, and date.
    - Prevent audit mutation from the UI.
    - Add tests for audit completeness and immutability.

9. [ ] Add admin portal API routes to apiroutes.md.
    - Document every Saber Tech admin browser route.
    - Document every Saber Tech admin API route, method, permission, request contract, response contract, and stable error body.
    - Document CSRF, idempotency, rate limit, audit, and export requirements.
    - Document that this portal is separate from the TMS Admin section.
    - Add tests or route-document checks to prevent undocumented admin routes from shipping.

10. [ ] Add production smoke coverage.
    - Smoke test Saber Tech admin sign-in.
    - Smoke test lead list, lead detail, note creation, contact event creation, follow-up scheduling, workflow update, and export denial/allow paths.
    - Use environment-provided credentials only.
    - Never store admin credentials in repo.
    - Add the smoke procedure to the production runbook.
