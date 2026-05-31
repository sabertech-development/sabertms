# Document Templates Completion Tasks

1. [ ] Add template dependency tracking.
    - Track dependencies on legal clauses, branding blocks, merge field sets, customer rules, and assignment rules.
    - Block deletion or incompatible edits when active templates depend on shared components.
    - Show dependencies in the inspector.

2. [ ] Add customer-specific terms.
    - Support customer-specific legal, payment, service, and notification terms.
    - Resolve customer terms during preview and generation.
    - Require approval for customer-specific term changes.

3. [ ] Add carrier-specific terms.
    - Support carrier packet, rate confirmation, tender, insurance, and service terms by carrier.
    - Resolve carrier terms during preview and generation.
    - Require approval for carrier-specific term changes.

4. [ ] Add multi-company and branch isolation.
    - Prevent one company or branch from seeing or using another company's templates.
    - Enforce company and branch scope in UI and backend contracts.
    - Add cross-company access tests.

5. [ ] Add template ownership and handoff.
    - Assign owner, backup owner, reviewer, and approver.
    - Show ownership in the library and inspector.
    - Require handoff before owner deactivation when active templates remain.

6. [ ] Add template deprecation planning.
    - Warn users before retiring templates used by active workflows.
    - Require replacement template or approved exception.
    - Audit deprecation decisions.

7. [ ] Add generation queue.
    - Queue large or batch document generation jobs.
    - Show queued, running, failed, retrying, and complete states.
    - Record failure reason and retry count.

8. [ ] Add watermark support.
    - Support draft, void, duplicate, revised, internal-only, and sample watermarks.
    - Apply watermarks based on template state and generation context.
    - Prevent external send when internal-only watermark is present.

9. [ ] Add attachment bundling.
    - Generate a document package from multiple templates and existing documents.
    - Preserve package order and metadata.
    - Audit package generation and download.

10. [ ] Add external recipient controls.
    - Define whether a template can be sent to customer, carrier, driver, internal users, accounting, or compliance.
    - Block unauthorized external recipients.
    - Validate recipient controls before publish.

11. [ ] Add template observability.
    - Track generation failures, render time, approval delays, usage counts, and output validation failures.
    - Emit structured logs for template operations.
    - Add alert thresholds for repeated generation failures.

12. [ ] Add accessibility and print quality checks.
    - Validate readable font sizes, margins, contrast, page headers, and print layout.
    - Ensure generated PDFs print cleanly.
    - Add QA checks for common document types.

13. [ ] Add migration and seed strategy.
    - Seed required base templates.
    - Preserve company-specific edits during migrations.
    - Validate seed data before enabling generation.

14. [ ] Add disaster recovery and export backup.
    - Back up templates, versions, legal clauses, branding blocks, and assignments.
    - Restore from backup when permitted.
    - Audit backup and restore actions.

15. [ ] Add e-signature integration readiness.
    - Prepare template metadata for future e-signature routing.
    - Identify signer roles, signature fields, routing order, and required documents.
    - Do not send to an e-signature provider until integration is implemented.

16. [ ] Add document template API contract tests.
    - Add route contract tests for create, update, preview, generate, publish, archive, clone, rollback, import, export, assignment, and audit paths.
    - Verify stable errors and permission gates.
    - Keep contract tests current with apiroutes.md.

17. [ ] Add template search and filters.
    - Search by name, type, status, owner, customer, carrier, branch, usage, approval state, and last updated time.
    - Preserve filter state in the URL.
    - Add tests for supported and invalid filters.

18. [ ] Add template inspector panel.
    - Show selected template metadata, versions, dependencies, assignments, usage, approvals, audit, and available actions.
    - Keep actions permission-gated.
    - Avoid placeholder text when no template is selected.

19. [ ] Add bulk actions.
    - Bulk archive, assign owner, request approval, export, retire, or validate selected templates when permitted.
    - Validate each selected template independently.
    - Report partial success and partial failure clearly.

20. [ ] Add template validation dashboard.
    - Show templates blocked from publish or generation.
    - Explain each blocking reason.
    - Link directly to the field, assignment, approval, dependency, or output issue.

21. [ ] Add broken assignment detection.
    - Detect defaults pointing to archived, retired, missing, expired, or unapproved templates.
    - Surface broken assignments in the library and inspector.
    - Block generation through broken assignments.

22. [ ] Add merge field catalog management.
    - Manage allowed fields with label, data type, source, sensitivity, external visibility, and example value.
    - Version catalog changes.
    - Audit field catalog create, update, retire, and restore actions.

23. [ ] Add field sensitivity levels.
    - Support internal, customer-visible, carrier-visible, accounting-only, compliance-only, and restricted field levels.
    - Enforce sensitivity during preview, generation, export, and external send.
    - Add tests for recipient-specific field visibility.

24. [ ] Add preview recipient mode.
    - Preview output as customer, carrier, driver, internal user, accounting, or compliance recipient.
    - Apply recipient-specific field visibility and redaction.
    - Show blocked fields without leaking values.

25. [ ] Add sample data policy.
    - Allow controlled synthetic sample data only for template design.
    - Mark sample previews clearly.
    - Block sample data from production generation, send, or audit-as-real workflows.

26. [ ] Add template locking.
    - Prevent simultaneous conflicting edits.
    - Show who is editing and when the lock expires.
    - Allow permitted users to release stale locks with audit.

27. [ ] Add approval comments and change requests.
    - Let approvers request specific changes.
    - Track requested changes, author response, and resolution state.
    - Preserve approval discussion history.

28. [ ] Add scheduled review cycle.
    - Require periodic review for legal, compliance, customer-facing, carrier-facing, and billing templates.
    - Show next review date and overdue review state.
    - Block publish when required review is overdue.

29. [ ] Add template and clause expiration dates.
    - Support expiration dates for templates and legal clauses.
    - Block expired templates and clauses from generation unless explicitly permitted.
    - Notify owners before expiration.

30. [ ] Add approval SLA tracking.
    - Track templates waiting on approval too long.
    - Show approval age and assigned approver.
    - Alert or task owners when SLA is breached.

31. [ ] Add template health status.
    - Show Ready, Draft, Needs Approval, Blocked, Broken Assignment, Deprecated, or Expired status.
    - Compute health from template state, approvals, dependencies, assignments, and validation.
    - Add tests for health status classification.

32. [ ] Add output storage policy.
    - Define where generated PDF and DOCX files are stored, linked, retained, and purged.
    - Link generated output to documents, loads, customers, carriers, invoices, or tasks as applicable.
    - Enforce retention and legal hold policy.

33. [ ] Add generated document immutability.
    - Preserve exactly what was generated and sent.
    - Store template id, version, data snapshot, generated file hash, actor, and timestamp.
    - Prevent later template edits from changing historical generated documents.

34. [ ] Add regeneration rules.
    - Control when a document can be regenerated, revised, voided, superseded, or duplicated.
    - Require reason for revision, void, and supersede actions.
    - Audit regeneration decisions.

35. [ ] Add external send workflow.
    - Generate and send documents to customer, carrier, driver, accounting, or compliance recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external send.

36. [ ] Add email body templates.
    - Separate document templates from email and message templates used to send documents.
    - Support approved email bodies by recipient type and document type.
    - Prevent document body content from being reused as email body without approval.

37. [ ] Add template security review.
    - Require security review for templates containing financial, compliance, legal, identity, or restricted data.
    - Record reviewer, review time, findings, and approval state.
    - Block publish when security review is required but missing.

38. [ ] Add render engine failure fallback.
    - Show operator-facing failure states when PDF or DOCX rendering fails.
    - Preserve failure reason, correlation id, and retry availability.
    - Avoid saving incomplete generated documents.

39. [ ] Add template performance limits.
    - Limit template complexity, nested repeating sections, output file size, and generation time.
    - Block or warn on templates that exceed limits.
    - Add tests for performance limit enforcement.

40. [ ] Add document template admin settings.
    - Configure global defaults for branding, page size, allowed file types, retention, watermarking, approval requirements, and generation limits.
    - Gate settings by admin permission.
    - Audit settings changes.

41. [ ] Add document template release acceptance checklist.
    - Define production-ready acceptance criteria for the Doc Templates tab.
    - Include route docs, tests, permissions, migrations, audit, redaction, preview, generation, approval, and smoke checks.
    - Block release until every acceptance item is verified.