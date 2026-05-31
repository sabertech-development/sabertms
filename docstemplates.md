# Document Templates Completion Tasks

1. [ ] Add broken assignment detection.
    - Detect defaults pointing to archived, retired, missing, expired, or unapproved templates.
    - Surface broken assignments in the library and inspector.
    - Block generation through broken assignments.

2. [ ] Add merge field catalog management.
    - Manage allowed fields with label, data type, source, sensitivity, external visibility, and example value.
    - Version catalog changes.
    - Audit field catalog create, update, retire, and restore actions.

3. [ ] Add field sensitivity levels.
    - Support internal, customer-visible, carrier-visible, accounting-only, compliance-only, and restricted field levels.
    - Enforce sensitivity during preview, generation, export, and external send.
    - Add tests for recipient-specific field visibility.

4. [ ] Add preview recipient mode.
    - Preview output as customer, carrier, driver, internal user, accounting, or compliance recipient.
    - Apply recipient-specific field visibility and redaction.
    - Show blocked fields without leaking values.

5. [ ] Add sample data policy.
    - Allow controlled synthetic sample data only for template design.
    - Mark sample previews clearly.
    - Block sample data from production generation, send, or audit-as-real workflows.

6. [ ] Add template locking.
    - Prevent simultaneous conflicting edits.
    - Show who is editing and when the lock expires.
    - Allow permitted users to release stale locks with audit.

7. [ ] Add approval comments and change requests.
    - Let approvers request specific changes.
    - Track requested changes, author response, and resolution state.
    - Preserve approval discussion history.

8. [ ] Add scheduled review cycle.
    - Require periodic review for legal, compliance, customer-facing, carrier-facing, and billing templates.
    - Show next review date and overdue review state.
    - Block publish when required review is overdue.

9. [ ] Add template and clause expiration dates.
    - Support expiration dates for templates and legal clauses.
    - Block expired templates and clauses from generation unless explicitly permitted.
    - Notify owners before expiration.

10. [ ] Add approval SLA tracking.
    - Track templates waiting on approval too long.
    - Show approval age and assigned approver.
    - Alert or task owners when SLA is breached.

11. [ ] Add template health status.
    - Show Ready, Draft, Needs Approval, Blocked, Broken Assignment, Deprecated, or Expired status.
    - Compute health from template state, approvals, dependencies, assignments, and validation.
    - Add tests for health status classification.

12. [ ] Add output storage policy.
    - Define where generated PDF and DOCX files are stored, linked, retained, and purged.
    - Link generated output to documents, loads, customers, carriers, invoices, or tasks as applicable.
    - Enforce retention and legal hold policy.

13. [ ] Add generated document immutability.
    - Preserve exactly what was generated and sent.
    - Store template id, version, data snapshot, generated file hash, actor, and timestamp.
    - Prevent later template edits from changing historical generated documents.

14. [ ] Add regeneration rules.
    - Control when a document can be regenerated, revised, voided, superseded, or duplicated.
    - Require reason for revision, void, and supersede actions.
    - Audit regeneration decisions.

15. [ ] Add external send workflow.
    - Generate and send documents to customer, carrier, driver, accounting, or compliance recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external send.

16. [ ] Add email body templates.
    - Separate document templates from email and message templates used to send documents.
    - Support approved email bodies by recipient type and document type.
    - Prevent document body content from being reused as email body without approval.

17. [ ] Add template security review.
    - Require security review for templates containing financial, compliance, legal, identity, or restricted data.
    - Record reviewer, review time, findings, and approval state.
    - Block publish when security review is required but missing.

18. [ ] Add render engine failure fallback.
    - Show operator-facing failure states when PDF or DOCX rendering fails.
    - Preserve failure reason, correlation id, and retry availability.
    - Avoid saving incomplete generated documents.

19. [ ] Add template performance limits.
    - Limit template complexity, nested repeating sections, output file size, and generation time.
    - Block or warn on templates that exceed limits.
    - Add tests for performance limit enforcement.

20. [ ] Add document template admin settings.
    - Configure global defaults for branding, page size, allowed file types, retention, watermarking, approval requirements, and generation limits.
    - Gate settings by admin permission.
    - Audit settings changes.

21. [ ] Add document template release acceptance checklist.
    - Define production-ready acceptance criteria for the Doc Templates tab.
    - Include route docs, tests, permissions, migrations, audit, redaction, preview, generation, approval, and smoke checks.
    - Block release until every acceptance item is verified.