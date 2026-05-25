# New Load Completion Tasks

1. [ ] Add audit and event requirements.
    - Write creation audit with actor, company, route, load id, source mode, sanitized payload summary, and correlation id.
    - Record template-created and tender-created source events when applicable.
    - Redact credentials, internal notes, restricted financial values, and sensitive contact data where required.
    - Keep audit behavior aligned with Loads command/event boundaries.

2. [ ] Add data quality checks.
    - Validate customer identity, lane completeness, date windows, references, rate fields, equipment requirements, hazmat data, and contact fields.
    - Surface missing data as specific blockers or warnings.
    - Prevent creation with unsafe required-field gaps.
    - Add route-safe error codes for validation failures.

3. [ ] Add enterprise UI structure.
    - Use compact sections for Identity, Customer, Lane, Stops, Equipment, Financials, Carrier, Documents, Notes, Review, and Submit.
    - Keep sections collapsible without hiding active blockers.
    - Use dense table-like controls for repeated references and stops.
    - Avoid oversized cards, marketing copy, demo examples, and visual clutter.

4. [ ] Add keyboard and accessibility behavior.
    - Support tab order through all required fields.
    - Focus the first invalid field after failed validation.
    - Provide accessible labels for add/remove reference and stop controls.
    - Keep errors readable without relying only on color.

5. [ ] Add responsive behavior.
    - Support desktop and tablet layouts.
    - Keep primary form and review panel scrollable.
    - Prevent fixed rails or panels from trapping the New Load workflow.
    - Keep action buttons visible without covering form fields.

6. [ ] Add backend tests.
    - Test successful `POST /api/loadboard/loads` creation.
    - Test duplicate load number rejection.
    - Test missing company scope, missing permission, missing CSRF, missing idempotency key, and malformed payload.
    - Test tender/template creation paths where they are used by the tab.

7. [ ] Add frontend tests.
    - Test required field validation.
    - Test permission-filtered accounting and document controls.
    - Test draft preservation and discard behavior.
    - Test successful create response handling and failed create value preservation.

8. [ ] Add route documentation.
    - Update `apiroutes.md` for every new or changed New Load route behavior.
    - Document browser route, API route, permission, CSRF, idempotency, audit, validation, and error behavior.
    - Note when a UI behavior adds no backend route.
    - Keep STLoads publication explicitly separate from local load creation.

9. [ ] Add production acceptance criteria.
    - Define the minimum complete New Load workflow for v1 production.
    - Require real backend creation, company scoping, audit, validation, and permission checks before release.
    - Require no demo data, fake records, or placeholder business entities.
    - Record accepted routes, tests, and manual QA evidence.

10. [ ] Add idempotency and duplicate-submit protection.
    - Generate a client idempotency key per unsent draft.
    - Send the key with create requests.
    - Disable repeated submit only while the same request is in flight.
    - Treat duplicate idempotency responses as the same created load.

11. [ ] Add CSRF enforcement.
    - Send `x-sabertms-csrf: loads.v1` on create and validation requests.
    - Reject missing or mismatched tokens on the backend.
    - Keep token behavior documented in `apiroutes.md`.
    - Add tests for accepted and rejected tokens.

12. [ ] Add company-scope enforcement.
    - Resolve company id from the authenticated session only.
    - Reject payload company overrides.
    - Ensure customer, carrier, location, template, and tender lookups stay inside the operator company.
    - Add cross-company denial tests.

13. [ ] Add customer lookup integration.
    - Support customer search from the New Load customer field.
    - Use real customer records only.
    - Preserve selected customer id separately from display text.
    - Handle empty, unauthorized, and offline lookup states.

14. [ ] Add location lookup integration.
    - Support origin, destination, and stop location lookup.
    - Store selected location ids where available.
    - Allow controlled manual entry only when company policy permits it.
    - Validate timezone and appointment fields against selected facilities.

15. [ ] Add carrier lookup integration.
    - Support carrier search from the Carrier section.
    - Surface insurance, authority, safety, and compliance status.
    - Prevent dispatch-ready creation with blocked carriers.
    - Keep unassigned creation available when coverage is not complete.

16. [ ] Add reference rule configuration.
    - Load company and customer-specific required reference rules.
    - Validate required reference types before create.
    - Allow optional custom references without breaking payload shape.
    - Add backend tests for missing required references.

17. [ ] Add stop row management.
    - Add, remove, and reorder stop rows.
    - Preserve stable stop row ids while editing.
    - Validate sequence, location, appointment window, and stop type.
    - Keep row controls compact and keyboard reachable.

18. [ ] Add hazmat workflow.
    - Capture hazmat flag, UN number, class, packing group, quantity, and emergency contact.
    - Require hazmat fields only when hazmat is selected.
    - Block unsafe create states with specific error codes.
    - Keep hazmat data excluded from STLoads publication unless explicitly supported.

19. [ ] Add temperature-controlled workflow.
    - Capture set point, min, max, unit, and reefer requirement.
    - Validate temperature values and ranges.
    - Surface temperature requirements in review and detail route payloads.
    - Add tests for missing and invalid temperature fields.

20. [ ] Add accessorial expectation entry.
    - Capture fuel, detention, layover, lumper, tolls, and other expected accessorials.
    - Keep billing fields permission-gated.
    - Validate currency and amount formats.
    - Preserve accessorial expectations for later accounting review.

21. [ ] Add margin preview.
    - Calculate preview only from explicit user-entered values.
    - Hide margin when the operator lacks financial permission.
    - Mark preview as non-posted until create succeeds.
    - Test empty and partial-rate behavior.

22. [ ] Add document requirement rules.
    - Load company/customer document requirement configuration.
    - Mark required, optional, and blocked document types.
    - Keep upload optional unless workflow rules require it.
    - Route post-create documents through documented document APIs.

23. [ ] Add review diff.
    - Show a compact review of entered identity, customer, lane, equipment, financial, carrier, and document values.
    - Highlight warnings and blockers separately.
    - Keep review values tied to draft state.
    - Avoid rendering blank rows in review.

24. [ ] Add unsaved-navigation protection.
    - Detect dirty drafts before leaving the New Load route.
    - Confirm explicit discard.
    - Preserve safe internal navigation within the authenticated session.
    - Clear protection after successful create or discard.

25. [ ] Add draft discard behavior.
    - Provide an explicit discard action.
    - Remove session draft state for the current operator.
    - Reset the form without creating a load record.
    - Add frontend tests for discard and recovery.

26. [ ] Add create success routing.
    - Route successful creates to `/loads/:load_id`.
    - Preserve created load id and load number in the success state.
    - Clear draft state only after confirmed backend success.
    - Add tests for success navigation.

27. [ ] Add create failure handling.
    - Preserve all entered values after failed create.
    - Surface safe error messages for validation, permission, conflict, rate limit, and backend errors.
    - Keep retry available for retryable failures.
    - Add tests for failed create state.

28. [ ] Add validation-only route support.
    - Wire validation checks to `POST /api/loadboard/loads/import/validate` when validating intake payloads.
    - Keep validation responses route-safe and machine-readable.
    - Do not create load records from validation-only calls.
    - Record route behavior in `apiroutes.md`.

29. [ ] Add template creation support.
    - Load templates from `GET /api/loadboard/loads/templates`.
    - Create from template through `POST /api/loadboard/loads/templates/:template_id/create-load`.
    - Preserve template source metadata.
    - Prevent unauthorized template use.

30. [ ] Add tender creation support.
    - Load available tenders from `GET /api/loadboard/loads/tenders`.
    - Accept tenders through `POST /api/loadboard/loads/tenders/:tender_id/accept`.
    - Reject tenders through `POST /api/loadboard/loads/tenders/:tender_id/reject`.
    - Prevent duplicate load creation from the same tender.

31. [ ] Add New Load observability.
    - Emit sanitized client events for open, validation, create attempt, create success, create failure, discard, and recover draft.
    - Include correlation id without exposing sensitive payload data.
    - Add backend audit events for create and intake actions.
    - Document event names and routes.

32. [ ] Add rate-limit behavior.
    - Return safe rate-limit responses from create and validation routes.
    - Preserve draft values after rate-limit responses.
    - Show retry timing when provided by the backend.
    - Add backend and frontend tests.

33. [ ] Add offline and degraded states.
    - Detect network failure during lookup, validation, and create.
    - Preserve entered values while offline.
    - Disable create only when backend submission cannot be trusted.
    - Avoid creating local fake load rows.

34. [ ] Add security review checklist.
    - Verify no credentials, tokens, or sensitive notes are logged.
    - Verify create payload sanitization and server-side authorization.
    - Verify financial fields and restricted customer data are permission-gated.
    - Record security review completion before production release.

35. [ ] Add New Load release runbook.
    - Document environment variables, routes, permissions, migrations, and smoke checks.
    - Include rollback criteria for create-route failures.
    - Include post-deploy checks for auth, create, detail redirect, and audit.
    - Keep runbook aligned with Code Engine deployment behavior.

36. [ ] Add New Load smoke test policy.
    - Define safe test-company payloads for `POST /api/loadboard/loads`.
    - Forbid production dummy loads, placeholder customers, fake carriers, and fake rates during smoke testing.
    - Require cleanup or archival instructions for any smoke-created test-company load.
    - Record smoke route, tester role, environment, result, and created load id without exposing credentials.
