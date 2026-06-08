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

1. [ ] Add export confirmation and reason capture.
    - Require an export reason before CSV or Excel export because lead exports contain personal contact data.
    - Show a concise confirmation that names the filters and export format before download.
    - Audit export allow and export denial paths.
    - Add tests for reason requirement, permissions, redaction, CSV format, Excel-compatible format, and rate limiting.
    - Record every route in `apiroutes.md`.

2. [ ] Add executive audit visibility.
    - Show a read-only audit panel for who viewed, exported, edited, contacted, assigned, suppressed, or converted leads.
    - Support filters by actor, lead, route family, operation, and date range.
    - Redact private notes, credentials, cookies, tokens, database URLs, and restricted customer data.
    - Add tests for audit search, redaction, permission denial, and immutable audit behavior.
    - Record every route in `apiroutes.md`.

3. [ ] Make the admin lead desk responsive for laptop and tablet use.
    - Keep the metric cards, filters, table, and inspector readable at common laptop and tablet widths.
    - Avoid horizontal overflow except inside the table region.
    - Keep touch targets usable and text inside controls from clipping.
    - Add frontend tests or documented visual checks for desktop, laptop, and tablet breakpoints.
    - Record every route in `apiroutes.md`.

4. [ ] Improve lead search quality.
    - Search by name, email, phone, company, owner, lead source, and trial state.
    - Normalize phone, email casing, whitespace, and company punctuation.
    - Keep search company-safe and permission-safe.
    - Add tests for query normalization, result ranking, no-result state, and tenant isolation.
    - Record every route in `apiroutes.md`.

5. [ ] Add lead source tracking.
    - Capture and display source values such as website, referral, campaign, direct, internal demo, and unknown.
    - Preserve source metadata from signup through lead list, lead detail, filters, metrics, and exports.
    - Ensure source tracking does not expose marketing tokens, private URLs, or raw request payloads.
    - Add tests for source capture, normalization, filtering, export redaction, and audit evidence.
    - Record every route in `apiroutes.md`.
