# Customers Completion Tasks

1. [ ] Add customer segmentation.
    - Support strategic, transactional, high-touch, enterprise, inactive, at-risk, and custom segments.
    - Allow segment-based filters and saved views.
    - Link segment to service rules and automation rules.
    - Audit segment changes.

2. [ ] Add customer-specific margin policy.
    - Store minimum margin, approval threshold, exception approver, and effective dates.
    - Permission-gate margin policy fields.
    - Link policy to New Load and pricing workflows.
    - Audit margin exceptions.

3. [ ] Add customer carrier insurance requirements.
    - Store insurance coverage requirements by customer.
    - Validate carrier compliance before assignment when required.
    - Surface insurance blockers in Loads.
    - Audit requirement changes.

4. [ ] Add customer-specific carrier compliance requirements.
    - Store carrier onboarding, safety, document, equipment, and certification requirements by customer.
    - Block carrier assignment when required compliance is missing.
    - Link blockers to carrier records and documents.
    - Audit compliance overrides.

5. [ ] Add customer onboarding checklist templates.
    - Create checklist templates by customer type or segment.
    - Apply template tasks during customer onboarding.
    - Track checklist completion and owner.
    - Audit checklist template changes.

6. [ ] Add customer offboarding workflow.
    - Support offboarding state, reason, owner, effective date, open load review, open invoice review, document retention review, and portal access removal.
    - Block offboarding when required open items remain.
    - Preserve historical records.
    - Audit offboarding actions.

7. [ ] Add customer communication templates.
    - Store customer-specific templates for tracking updates, tender responses, document requests, billing notices, and escalation notices.
    - Support approval before template activation.
    - Redact restricted merge fields by permission.
    - Audit template changes.

8. [ ] Add customer portal impersonation support.
    - Allow authorized admins to view portal experience as a customer user.
    - Require reason and elevated permission.
    - Log impersonation start, end, actor, target user, and correlation id.
    - Prevent impersonation from mutating customer data unless explicitly allowed.

9. [ ] Add customer API subscriptions.
    - Support customer webhook/API subscriptions for load updates, tracking updates, documents, invoices, and tender events.
    - Store endpoint, event types, status, owner, and last delivery state.
    - Redact secrets and tokens.
    - Audit subscription changes.

10. [ ] Add customer webhook delivery history.
    - Track webhook delivery attempts, status, response code, retry count, and failure reason.
    - Link failed deliveries to Tasks.
    - Redact payloads unless permissioned.
    - Add retry and suppression controls.

11. [ ] Add customer reference validation patterns.
    - Store required reference names, regex patterns, length rules, uniqueness rules, and effective dates.
    - Validate references in New Load and tender intake.
    - Return operator-facing validation errors.
    - Audit pattern changes.

12. [ ] Add facility appointment scheduling integration.
    - Store customer facility scheduling provider, credentials reference, scheduling rules, and enabled state.
    - Link appointment scheduling to Loads and Tracking.
    - Surface scheduling failures without exposing credentials.
    - Audit integration changes.

13. [ ] Add customer holiday calendar import.
    - Support calendar import for customer and location holidays.
    - Validate duplicate dates, invalid dates, timezone conflicts, and inactive calendars.
    - Preview changes before import.
    - Audit imported calendar changes.

14. [ ] Add customer data retention policy.
    - Define retention periods for profile, contacts, locations, documents, notes, audit, API events, and portal users.
    - Enforce legal hold overrides.
    - Document purge eligibility.
    - Add tests for retention policy classification.

15. [ ] Add customer purge workflow.
    - Require admin permission and retention eligibility.
    - Preview affected records before purge.
    - Block purge when legal hold or active operational references exist.
    - Audit purge decisions.

16. [ ] Add customer notification consent controls.
    - Track consent for email, SMS, portal, EDI, and automated notifications.
    - Link consent to contacts and communication preferences.
    - Prevent sending where consent is missing or revoked.
    - Audit consent changes.

17. [ ] Add customer security incident handling.
    - Track customer-specific security incidents, owner, severity, affected systems, status, and resolution.
    - Link incidents to portal users, API subscriptions, audit events, and tasks.
    - Permission-gate incident details.
    - Audit incident updates.

18. [ ] Add customer account health model.
    - Calculate health from credit state, service SLA, tender performance, claims, disputes, missing setup, communication failures, and volume trend.
    - Show health in table and inspector.
    - Link each health factor to source records.
    - Add tests for health scoring.

19. [ ] Add customer churn risk model.
    - Calculate at-risk state from declining volume, poor service, disputes, claims, failed tenders, and account inactivity.
    - Show at-risk reason in the inspector.
    - Link at-risk customers to account owner tasks.
    - Add tests for churn risk mapping.

20. [ ] Add customer lane profitability.
    - Show profitability by customer lane when permissioned.
    - Include volume, average margin, accessorial impact, claims, and dispute impact.
    - Link lane profitability to pricing and contract workflows.
    - Redact financial fields without permission.

21. [ ] Add customer lane history.
    - Track historical lanes by origin, destination, equipment, mode, volume, last shipment, and service performance.
    - Show lane history in the customer inspector.
    - Link lanes to Loads and Contracts.
    - Add filters by active and inactive lanes.

22. [ ] Add customer lane preferences.
    - Store preferred lanes, restricted lanes, preferred equipment, service expectations, and special instructions.
    - Apply lane preferences in New Load and tender workflows.
    - Surface conflicts before load creation.
    - Audit preference changes.

23. [ ] Add customer carrier preferences.
    - Store preferred carriers, backup carriers, and customer-specific carrier notes.
    - Surface preferences during carrier assignment.
    - Permission-gate sensitive carrier notes.
    - Audit carrier preference changes.

24. [ ] Add customer blocked carriers.
    - Store blocked carriers, reason, effective date, expiration date, and approver.
    - Prevent blocked carrier assignment for the customer.
    - Allow authorized override with reason when policy permits.
    - Audit block and override actions.

25. [ ] Add customer commodity profile.
    - Store common commodities, handling requirements, temperature requirements, hazmat state, value risk, and packaging notes.
    - Apply commodity defaults in New Load.
    - Link commodity profile to carrier compliance and document requirements.
    - Audit commodity profile changes.

26. [ ] Add customer restricted commodities.
    - Store prohibited commodities and restricted commodity handling rules.
    - Block or warn during New Load creation.
    - Require approval for restricted commodity overrides.
    - Audit restricted commodity decisions.

27. [ ] Add customer change approval matrix.
    - Define approvers by change type, customer segment, risk level, and field sensitivity.
    - Route approval requests to the correct owner.
    - Prevent unauthorized approvals.
    - Audit matrix changes and approvals.

28. [ ] Add customer operational playbook.
    - Store dispatch instructions, escalation rules, after-hours process, facility quirks, document process, billing process, and exception handling.
    - Show playbook in the customer inspector.
    - Permission-gate sensitive instructions.
    - Audit playbook changes.

29. [ ] Add customer knowledge base attachments.
    - Link SOPs, contracts, routing guides, onboarding docs, compliance docs, and customer instructions.
    - Permission-gate sensitive attachments.
    - Link attachments to Documents.
    - Audit attachment links.

30. [ ] Add customer record locking behavior.
    - Detect concurrent edits to customer profile, contacts, locations, billing rules, service rules, tender rules, and contracts.
    - Warn operators before overwriting newer data.
    - Preserve both versions when conflicts occur.
    - Add concurrency tests.

31. [ ] Add customer stale data review cycle.
    - Flag customers whose profile, contacts, billing rules, service rules, locations, or contracts have not been reviewed within policy.
    - Route stale data reviews to account owners.
    - Track review completion and next review date.
    - Audit review outcomes.

32. [ ] Add customer data ownership labels.
    - Label each customer section with accountable owner group.
    - Use ownership labels in tasks, approvals, data quality issues, and audit.
    - Show ownership in the inspector.
    - Add tests for owner routing.

33. [ ] Add customer API versioning.
    - Version customer API response contracts.
    - Document supported and deprecated fields.
    - Preserve backward compatibility for active integrations.
    - Add contract tests for versioned responses.

34. [ ] Add customer sandbox record policy.
    - Mark sandbox and test customer records explicitly.
    - Prevent sandbox records from production loads, exports, invoices, tenders, and customer notifications.
    - Hide sandbox records from default production views.
    - Audit sandbox record creation and use.
