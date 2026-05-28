# Document Templates Completion Tasks

1. [ ] Add template audit trail.
    - Audit create, edit, approve, publish, archive, generate, download, and delete events.
    - Include actor, route, operation, template id, version, timestamp, and correlation id.
    - Redact sensitive values from audit output.

2. [ ] Add data redaction rules.
    - Prevent restricted internal notes, margins, credentials, private contact data, and hidden accounting fields from rendering in external templates.
    - Validate redaction before preview and generation.
    - Add tests for customer-facing and carrier-facing redaction.

3. [ ] Add output naming rules.
    - Generate predictable file names using load number, document type, customer, and date.
    - Remove unsafe filename characters.
    - Avoid collisions when regenerating documents.

4. [ ] Add localization and timezone handling.
    - Render dates, times, currency, and addresses consistently.
    - Use load, customer, or company timezone rules where applicable.
    - Add tests for timezone and currency formatting.

5. [ ] Add signature blocks.
    - Support internal, customer, carrier, and driver signature blocks.
    - Require signature blocks only for template types that need them.
    - Preserve signature metadata in generated documents.

6. [ ] Add legal text controls.
    - Manage terms and conditions, insurance language, payment terms, and claims language as controlled sections.
    - Version legal text separately from free-form body content.
    - Require approval for legal text changes.

7. [ ] Add template tests.
    - Test required fields, permissions, versioning, approval, redaction, preview, PDF route contracts, DOCX route contracts, and generated metadata.
    - Cover invalid template state transitions.
    - Cover default assignment precedence.

8. [ ] Record document template routes in apiroutes.md.
    - Document list, create, update, preview, publish, archive, clone, generate PDF, export DOCX, assignment, usage, and audit routes.
    - Include required permissions, request fields, response fields, stable errors, and audit requirements.
    - Keep route documentation current as tasks are completed.

9. [ ] Add template import and export.
    - Export templates with metadata, versions, merge fields, legal sections, and assignment rules.
    - Import templates into another environment or company.
    - Validate imported templates before activation.

10. [ ] Add template rollback.
    - Restore a prior published version when permitted.
    - Record rollback actor, reason, source version, and target version.
    - Audit every rollback action.

11. [ ] Add template diff viewer.
    - Show changes between template versions before approval.
    - Compare body, fields, legal text, branding, page settings, and assignment rules.
    - Highlight restricted-field changes.

12. [ ] Add conditional template logic.
    - Support conditional sections for detention, hazmat, temperature control, accessorials, customer rules, and carrier rules.
    - Validate condition syntax before save.
    - Test conditions against preview load data.

13. [ ] Add repeating sections.
    - Support repeated stops, freight lines, accessorials, references, charges, and linked documents.
    - Preserve table and page layout when repeated data grows.
    - Block unresolved repeating-section fields.

14. [ ] Add calculation fields.
    - Support calculated totals, subtotals, fuel, accessorial totals, weight totals, pallet counts, and margin-hidden totals.
    - Prevent restricted margin fields from rendering externally.
    - Add tests for calculation accuracy.

15. [ ] Add table layout controls.
    - Support stable tables for charges, stops, references, freight items, and documents.
    - Preserve column widths and alignment in PDF and DOCX output.
    - Prevent table overflow.

16. [ ] Add page break controls.
    - Prevent important sections from splitting awkwardly across pages.
    - Support keep-with-next and section break rules.
    - Add PDF layout tests for long templates.

17. [ ] Add required output validation.
    - Validate generated PDF and DOCX before saving.
    - Block output with unresolved merge fields, missing required sections, or restricted fields.
    - Store validation result with generated document metadata.

18. [ ] Add template dependency tracking.
    - Track dependencies on legal clauses, branding blocks, merge field sets, customer rules, and assignment rules.
    - Block deletion or incompatible edits when active templates depend on shared components.
    - Show dependencies in the inspector.

19. [ ] Add customer-specific terms.
    - Support customer-specific legal, payment, service, and notification terms.
    - Resolve customer terms during preview and generation.
    - Require approval for customer-specific term changes.

20. [ ] Add carrier-specific terms.
    - Support carrier packet, rate confirmation, tender, insurance, and service terms by carrier.
    - Resolve carrier terms during preview and generation.
    - Require approval for carrier-specific term changes.

21. [ ] Add multi-company and branch isolation.
    - Prevent one company or branch from seeing or using another company's templates.
    - Enforce company and branch scope in UI and backend contracts.
    - Add cross-company access tests.

22. [ ] Add template ownership and handoff.
    - Assign owner, backup owner, reviewer, and approver.
    - Show ownership in the library and inspector.
    - Require handoff before owner deactivation when active templates remain.

23. [ ] Add template deprecation planning.
    - Warn users before retiring templates used by active workflows.
    - Require replacement template or approved exception.
    - Audit deprecation decisions.

24. [ ] Add generation queue.
    - Queue large or batch document generation jobs.
    - Show queued, running, failed, retrying, and complete states.
    - Record failure reason and retry count.

25. [ ] Add watermark support.
    - Support draft, void, duplicate, revised, internal-only, and sample watermarks.
    - Apply watermarks based on template state and generation context.
    - Prevent external send when internal-only watermark is present.

26. [ ] Add attachment bundling.
    - Generate a document package from multiple templates and existing documents.
    - Preserve package order and metadata.
    - Audit package generation and download.

27. [ ] Add external recipient controls.
    - Define whether a template can be sent to customer, carrier, driver, internal users, accounting, or compliance.
    - Block unauthorized external recipients.
    - Validate recipient controls before publish.

28. [ ] Add template observability.
    - Track generation failures, render time, approval delays, usage counts, and output validation failures.
    - Emit structured logs for template operations.
    - Add alert thresholds for repeated generation failures.

29. [ ] Add accessibility and print quality checks.
    - Validate readable font sizes, margins, contrast, page headers, and print layout.
    - Ensure generated PDFs print cleanly.
    - Add QA checks for common document types.

30. [ ] Add migration and seed strategy.
    - Seed required base templates.
    - Preserve company-specific edits during migrations.
    - Validate seed data before enabling generation.

31. [ ] Add disaster recovery and export backup.
    - Back up templates, versions, legal clauses, branding blocks, and assignments.
    - Restore from backup when permitted.
    - Audit backup and restore actions.

32. [ ] Add e-signature integration readiness.
    - Prepare template metadata for future e-signature routing.
    - Identify signer roles, signature fields, routing order, and required documents.
    - Do not send to an e-signature provider until integration is implemented.

33. [ ] Add document template API contract tests.
    - Add route contract tests for create, update, preview, generate, publish, archive, clone, rollback, import, export, assignment, and audit paths.
    - Verify stable errors and permission gates.
    - Keep contract tests current with apiroutes.md.

34. [ ] Add template search and filters.
    - Search by name, type, status, owner, customer, carrier, branch, usage, approval state, and last updated time.
    - Preserve filter state in the URL.
    - Add tests for supported and invalid filters.

35. [ ] Add template inspector panel.
    - Show selected template metadata, versions, dependencies, assignments, usage, approvals, audit, and available actions.
    - Keep actions permission-gated.
    - Avoid placeholder text when no template is selected.

36. [ ] Add bulk actions.
    - Bulk archive, assign owner, request approval, export, retire, or validate selected templates when permitted.
    - Validate each selected template independently.
    - Report partial success and partial failure clearly.

37. [ ] Add template validation dashboard.
    - Show templates blocked from publish or generation.
    - Explain each blocking reason.
    - Link directly to the field, assignment, approval, dependency, or output issue.

38. [ ] Add broken assignment detection.
    - Detect defaults pointing to archived, retired, missing, expired, or unapproved templates.
    - Surface broken assignments in the library and inspector.
    - Block generation through broken assignments.

39. [ ] Add merge field catalog management.
    - Manage allowed fields with label, data type, source, sensitivity, external visibility, and example value.
    - Version catalog changes.
    - Audit field catalog create, update, retire, and restore actions.

40. [ ] Add field sensitivity levels.
    - Support internal, customer-visible, carrier-visible, accounting-only, compliance-only, and restricted field levels.
    - Enforce sensitivity during preview, generation, export, and external send.
    - Add tests for recipient-specific field visibility.

41. [ ] Add preview recipient mode.
    - Preview output as customer, carrier, driver, internal user, accounting, or compliance recipient.
    - Apply recipient-specific field visibility and redaction.
    - Show blocked fields without leaking values.

42. [ ] Add sample data policy.
    - Allow controlled synthetic sample data only for template design.
    - Mark sample previews clearly.
    - Block sample data from production generation, send, or audit-as-real workflows.

43. [ ] Add template locking.
    - Prevent simultaneous conflicting edits.
    - Show who is editing and when the lock expires.
    - Allow permitted users to release stale locks with audit.

44. [ ] Add approval comments and change requests.
    - Let approvers request specific changes.
    - Track requested changes, author response, and resolution state.
    - Preserve approval discussion history.

45. [ ] Add scheduled review cycle.
    - Require periodic review for legal, compliance, customer-facing, carrier-facing, and billing templates.
    - Show next review date and overdue review state.
    - Block publish when required review is overdue.

46. [ ] Add template and clause expiration dates.
    - Support expiration dates for templates and legal clauses.
    - Block expired templates and clauses from generation unless explicitly permitted.
    - Notify owners before expiration.

47. [ ] Add approval SLA tracking.
    - Track templates waiting on approval too long.
    - Show approval age and assigned approver.
    - Alert or task owners when SLA is breached.

48. [ ] Add template health status.
    - Show Ready, Draft, Needs Approval, Blocked, Broken Assignment, Deprecated, or Expired status.
    - Compute health from template state, approvals, dependencies, assignments, and validation.
    - Add tests for health status classification.

49. [ ] Add output storage policy.
    - Define where generated PDF and DOCX files are stored, linked, retained, and purged.
    - Link generated output to documents, loads, customers, carriers, invoices, or tasks as applicable.
    - Enforce retention and legal hold policy.

50. [ ] Add generated document immutability.
    - Preserve exactly what was generated and sent.
    - Store template id, version, data snapshot, generated file hash, actor, and timestamp.
    - Prevent later template edits from changing historical generated documents.

51. [ ] Add regeneration rules.
    - Control when a document can be regenerated, revised, voided, superseded, or duplicated.
    - Require reason for revision, void, and supersede actions.
    - Audit regeneration decisions.

52. [ ] Add external send workflow.
    - Generate and send documents to customer, carrier, driver, accounting, or compliance recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external send.

53. [ ] Add email body templates.
    - Separate document templates from email and message templates used to send documents.
    - Support approved email bodies by recipient type and document type.
    - Prevent document body content from being reused as email body without approval.

54. [ ] Add template security review.
    - Require security review for templates containing financial, compliance, legal, identity, or restricted data.
    - Record reviewer, review time, findings, and approval state.
    - Block publish when security review is required but missing.

55. [ ] Add render engine failure fallback.
    - Show operator-facing failure states when PDF or DOCX rendering fails.
    - Preserve failure reason, correlation id, and retry availability.
    - Avoid saving incomplete generated documents.

56. [ ] Add template performance limits.
    - Limit template complexity, nested repeating sections, output file size, and generation time.
    - Block or warn on templates that exceed limits.
    - Add tests for performance limit enforcement.

57. [ ] Add document template admin settings.
    - Configure global defaults for branding, page size, allowed file types, retention, watermarking, approval requirements, and generation limits.
    - Gate settings by admin permission.
    - Audit settings changes.

58. [ ] Add document template release acceptance checklist.
    - Define production-ready acceptance criteria for the Doc Templates tab.
    - Include route docs, tests, permissions, migrations, audit, redaction, preview, generation, approval, and smoke checks.
    - Block release until every acceptance item is verified.
