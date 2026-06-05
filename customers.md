# Customers Completion Tasks

1. [ ] Add customer lane preferences.
    - Store preferred lanes, restricted lanes, preferred equipment, service expectations, and special instructions.
    - Apply lane preferences in New Load and tender workflows.
    - Surface conflicts before load creation.
    - Audit preference changes.

2. [ ] Add customer carrier preferences.
    - Store preferred carriers, backup carriers, and customer-specific carrier notes.
    - Surface preferences during carrier assignment.
    - Permission-gate sensitive carrier notes.
    - Audit carrier preference changes.

3. [ ] Add customer blocked carriers.
    - Store blocked carriers, reason, effective date, expiration date, and approver.
    - Prevent blocked carrier assignment for the customer.
    - Allow authorized override with reason when policy permits.
    - Audit block and override actions.

4. [ ] Add customer commodity profile.
    - Store common commodities, handling requirements, temperature requirements, hazmat state, value risk, and packaging notes.
    - Apply commodity defaults in New Load.
    - Link commodity profile to carrier compliance and document requirements.
    - Audit commodity profile changes.

5. [ ] Add customer restricted commodities.
    - Store prohibited commodities and restricted commodity handling rules.
    - Block or warn during New Load creation.
    - Require approval for restricted commodity overrides.
    - Audit restricted commodity decisions.

6. [ ] Add customer change approval matrix.
    - Define approvers by change type, customer segment, risk level, and field sensitivity.
    - Route approval requests to the correct owner.
    - Prevent unauthorized approvals.
    - Audit matrix changes and approvals.

7. [ ] Add customer operational playbook.
    - Store dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, and exception handling.
    - Show playbook in the customer inspector.
    - Permission-gate sensitive instructions.
    - Audit playbook changes.

8. [ ] Add customer knowledge base attachments.
    - Link SOPs, contracts, routing guides, onboarding docs, compliance docs, and customer instructions.
    - Permission-gate sensitive attachments.
    - Link attachments to Documents.
    - Audit attachment links.

9. [ ] Add customer record locking behavior.
    - Detect concurrent edits to customer profile, contacts, locations, billing rules, service rules, tender rules, and contracts.
    - Warn operators before overwriting newer data.
    - Preserve both versions when conflicts occur.
    - Add concurrency tests.

10. [ ] Add customer stale data review cycle.
    - Flag customers whose profile, contacts, billing rules, service rules, locations, or contracts have not been reviewed within policy.
    - Route stale data reviews to account owners.
    - Track review completion and next review date.
    - Audit review outcomes.

11. [ ] Add customer data ownership labels.
    - Label each customer section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

12. [ ] Add customer API versioning.
    - Version customer API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

13. [ ] Add customer sandbox record policy.
    - Mark sandbox and test customer records explicitly.
    - Prevent sandbox records from production loads, exports, invoices, tenders, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.
