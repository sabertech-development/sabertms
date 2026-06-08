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

1. [ ] Add production smoke coverage.
    - Smoke test Saber Tech admin sign-in.
    - Smoke test lead list, lead detail, note creation, contact event creation, follow-up scheduling, workflow update, and export denial/allow paths.
    - Use environment-provided credentials only.
    - Never store admin credentials in repo.
    - Add the smoke procedure to the production runbook.
