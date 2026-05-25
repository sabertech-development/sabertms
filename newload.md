# New Load Completion Tasks

1. [ ] Add equipment and service requirements.
    - Capture equipment type, length, weight, temperature range, team requirement, hazmat requirement, and special handling.
    - Validate hazmat UN number, class, packing group, and emergency contact when hazmat is required.
    - Show dispatch blockers when equipment or compliance requirements are incomplete.
    - Keep requirements route-compatible with `POST /api/loadboard/loads`.

2. [ ] Add customer rate and carrier cost entry.
    - Capture customer rate, carrier cost, fuel, accessorial expectations, currency, and margin preview.
    - Permission-gate accounting fields with `loads.accounting` or compatible legacy permission.
    - Prevent unauthorized users from seeing or submitting restricted financial fields.
    - Avoid calculating margin from missing or fabricated values.

3. [ ] Add carrier assignment preparation.
    - Allow carrier unassigned at creation when dispatch has not covered the load.
    - Support selected carrier, driver contact, carrier contact, equipment match, and compliance indicators.
    - Block dispatch-ready state when carrier eligibility is missing or failed.
    - Keep STLoads publication separate from local creation.

4. [ ] Add document readiness setup.
    - Capture required document checklist based on company configuration.
    - Mark BOL, POD, rate confirmation, lumper, hazmat certification, and customer-specific documents as required where applicable.
    - Do not require document upload to create a normal entered load unless the configured workflow requires it.
    - Route later document work through `GET /api/loadboard/loads/:id/documents` and document mutation routes.

5. [ ] Add tender and template intake modes.
    - Allow operators to start from blank load, customer tender, reusable template, or recurring lane template.
    - Preserve source metadata when creating from tender or template.
    - Prevent accidental duplicate creation from the same tender.
    - Keep tender acceptance and template creation audited.

6. [ ] Add validation and review before submit.
    - Show field-level errors with stable machine-code mapping.
    - Show a compact review panel before final create.
    - Separate warnings from hard blockers.
    - Keep the submit button disabled only for true blockers.

7. [ ] Add create submission behavior.
    - Require authentication, company scope, `loads.create` permission, `x-sabertms-csrf: loads.v1`, and idempotency key.
    - Submit only sanitized, route-supported payload fields.
    - On success, route to the created load detail or keep the operator in New Load with a clear created state.
    - On failure, preserve entered values and show route-safe error text.

8. [ ] Add draft handling without fake records.
    - Store unsent local drafts only in authenticated browser state or a real draft route if one is created later.
    - Clearly distinguish unsent local draft from created database load.
    - Do not render local drafts in the production Loads table as backend records.
    - Clear draft state after confirmed create or explicit operator discard.

9. [ ] Add permission and role behavior.
    - Hide New Load entry when the user lacks `loads.create` or compatible legacy permission.
    - Keep accounting, document, STLoads, and admin-only controls permission-filtered.
    - Return safe denied states without exposing restricted fields.
    - Verify roles against `docs/loads-role-management.md`.

10. [ ] Add audit and event requirements.
    - Write creation audit with actor, company, route, load id, source mode, sanitized payload summary, and correlation id.
    - Record template-created and tender-created source events when applicable.
    - Redact credentials, internal notes, restricted financial values, and sensitive contact data where required.
    - Keep audit behavior aligned with Loads command/event boundaries.

11. [ ] Add data quality checks.
    - Validate customer identity, lane completeness, date windows, references, rate fields, equipment requirements, hazmat data, and contact fields.
    - Surface missing data as specific blockers or warnings.
    - Prevent creation with unsafe required-field gaps.
    - Add route-safe error codes for validation failures.

12. [ ] Add enterprise UI structure.
    - Use compact sections for Identity, Customer, Lane, Stops, Equipment, Financials, Carrier, Documents, Notes, Review, and Submit.
    - Keep sections collapsible without hiding active blockers.
    - Use dense table-like controls for repeated references and stops.
    - Avoid oversized cards, marketing copy, demo examples, and visual clutter.

13. [ ] Add keyboard and accessibility behavior.
    - Support tab order through all required fields.
    - Focus the first invalid field after failed validation.
    - Provide accessible labels for add/remove reference and stop controls.
    - Keep errors readable without relying only on color.

14. [ ] Add responsive behavior.
    - Support desktop and tablet layouts.
    - Keep primary form and review panel scrollable.
    - Prevent fixed rails or panels from trapping the New Load workflow.
    - Keep action buttons visible without covering form fields.

15. [ ] Add backend tests.
    - Test successful `POST /api/loadboard/loads` creation.
    - Test duplicate load number rejection.
    - Test missing company scope, missing permission, missing CSRF, missing idempotency key, and malformed payload.
    - Test tender/template creation paths where they are used by the tab.

16. [ ] Add frontend tests.
    - Test required field validation.
    - Test permission-filtered accounting and document controls.
    - Test draft preservation and discard behavior.
    - Test successful create response handling and failed create value preservation.

17. [ ] Add route documentation.
    - Update `apiroutes.md` for every new or changed New Load route behavior.
    - Document browser route, API route, permission, CSRF, idempotency, audit, validation, and error behavior.
    - Note when a UI behavior adds no backend route.
    - Keep STLoads publication explicitly separate from local load creation.

18. [ ] Add production acceptance criteria.
    - Define the minimum complete New Load workflow for v1 production.
    - Require real backend creation, company scoping, audit, validation, and permission checks before release.
    - Require no demo data, fake records, or placeholder business entities.
    - Record accepted routes, tests, and manual QA evidence.

19. [ ] Add idempotency and duplicate-submit protection.
    - Generate a client idempotency key per unsent draft.
    - Send the key with create requests.
    - Disable repeated submit only while the same request is in flight.
    - Treat duplicate idempotency responses as the same created load.

20. [ ] Add CSRF enforcement.
    - Send `x-sabertms-csrf: loads.v1` on create and validation requests.
    - Reject missing or mismatched tokens on the backend.
    - Keep token behavior documented in `apiroutes.md`.
    - Add tests for accepted and rejected tokens.

21. [ ] Add company-scope enforcement.
    - Resolve company id from the authenticated session only.
    - Reject payload company overrides.
    - Ensure customer, carrier, location, template, and tender lookups stay inside the operator company.
    - Add cross-company denial tests.

22. [ ] Add customer lookup integration.
    - Support customer search from the New Load customer field.
    - Use real customer records only.
    - Preserve selected customer id separately from display text.
    - Handle empty, unauthorized, and offline lookup states.

23. [ ] Add location lookup integration.
    - Support origin, destination, and stop location lookup.
    - Store selected location ids where available.
    - Allow controlled manual entry only when company policy permits it.
    - Validate timezone and appointment fields against selected facilities.

24. [ ] Add carrier lookup integration.
    - Support carrier search from the Carrier section.
    - Surface insurance, authority, safety, and compliance status.
    - Prevent dispatch-ready creation with blocked carriers.
    - Keep unassigned creation available when coverage is not complete.

25. [ ] Add reference rule configuration.
    - Load company and customer-specific required reference rules.
    - Validate required reference types before create.
    - Allow optional custom references without breaking payload shape.
    - Add backend tests for missing required references.

26. [ ] Add stop row management.
    - Add, remove, and reorder stop rows.
    - Preserve stable stop row ids while editing.
    - Validate sequence, location, appointment window, and stop type.
    - Keep row controls compact and keyboard reachable.

27. [ ] Add hazmat workflow.
    - Capture hazmat flag, UN number, class, packing group, quantity, and emergency contact.
    - Require hazmat fields only when hazmat is selected.
    - Block unsafe create states with specific error codes.
    - Keep hazmat data excluded from STLoads publication unless explicitly supported.

28. [ ] Add temperature-controlled workflow.
    - Capture set point, min, max, unit, and reefer requirement.
    - Validate temperature values and ranges.
    - Surface temperature requirements in review and detail route payloads.
    - Add tests for missing and invalid temperature fields.

29. [ ] Add accessorial expectation entry.
    - Capture fuel, detention, layover, lumper, tolls, and other expected accessorials.
    - Keep billing fields permission-gated.
    - Validate currency and amount formats.
    - Preserve accessorial expectations for later accounting review.

30. [ ] Add margin preview.
    - Calculate preview only from explicit user-entered values.
    - Hide margin when the operator lacks financial permission.
    - Mark preview as non-posted until create succeeds.
    - Test empty and partial-rate behavior.

31. [ ] Add document requirement rules.
    - Load company/customer document requirement configuration.
    - Mark required, optional, and blocked document types.
    - Keep upload optional unless workflow rules require it.
    - Route post-create documents through documented document APIs.

32. [ ] Add review diff.
    - Show a compact review of entered identity, customer, lane, equipment, financial, carrier, and document values.
    - Highlight warnings and blockers separately.
    - Keep review values tied to draft state.
    - Avoid rendering blank rows in review.

33. [ ] Add unsaved-navigation protection.
    - Detect dirty drafts before leaving the New Load route.
    - Confirm explicit discard.
    - Preserve safe internal navigation within the authenticated session.
    - Clear protection after successful create or discard.

34. [ ] Add draft discard behavior.
    - Provide an explicit discard action.
    - Remove session draft state for the current operator.
    - Reset the form without creating a load record.
    - Add frontend tests for discard and recovery.

35. [ ] Add create success routing.
    - Route successful creates to `/loads/:load_id`.
    - Preserve created load id and load number in the success state.
    - Clear draft state only after confirmed backend success.
    - Add tests for success navigation.

36. [ ] Add create failure handling.
    - Preserve all entered values after failed create.
    - Surface safe error messages for validation, permission, conflict, rate limit, and backend errors.
    - Keep retry available for retryable failures.
    - Add tests for failed create state.

37. [ ] Add validation-only route support.
    - Wire validation checks to `POST /api/loadboard/loads/import/validate` when validating intake payloads.
    - Keep validation responses route-safe and machine-readable.
    - Do not create load records from validation-only calls.
    - Record route behavior in `apiroutes.md`.

38. [ ] Add template creation support.
    - Load templates from `GET /api/loadboard/loads/templates`.
    - Create from template through `POST /api/loadboard/loads/templates/:template_id/create-load`.
    - Preserve template source metadata.
    - Prevent unauthorized template use.

39. [ ] Add tender creation support.
    - Load available tenders from `GET /api/loadboard/loads/tenders`.
    - Accept tenders through `POST /api/loadboard/loads/tenders/:tender_id/accept`.
    - Reject tenders through `POST /api/loadboard/loads/tenders/:tender_id/reject`.
    - Prevent duplicate load creation from the same tender.

40. [ ] Add New Load observability.
    - Emit sanitized client events for open, validation, create attempt, create success, create failure, discard, and recover draft.
    - Include correlation id without exposing sensitive payload data.
    - Add backend audit events for create and intake actions.
    - Document event names and routes.

41. [ ] Add rate-limit behavior.
    - Return safe rate-limit responses from create and validation routes.
    - Preserve draft values after rate-limit responses.
    - Show retry timing when provided by the backend.
    - Add backend and frontend tests.

42. [ ] Add offline and degraded states.
    - Detect network failure during lookup, validation, and create.
    - Preserve entered values while offline.
    - Disable create only when backend submission cannot be trusted.
    - Avoid creating local fake load rows.

43. [ ] Add security review checklist.
    - Verify no credentials, tokens, or sensitive notes are logged.
    - Verify create payload sanitization and server-side authorization.
    - Verify financial fields and restricted customer data are permission-gated.
    - Record security review completion before production release.

44. [ ] Add New Load release runbook.
    - Document environment variables, routes, permissions, migrations, and smoke checks.
    - Include rollback criteria for create-route failures.
    - Include post-deploy checks for auth, create, detail redirect, and audit.
    - Keep runbook aligned with Code Engine deployment behavior.

45. [ ] Add New Load smoke test policy.
    - Define safe test-company payloads for `POST /api/loadboard/loads`.
    - Forbid production dummy loads, placeholder customers, fake carriers, and fake rates during smoke testing.
    - Require cleanup or archival instructions for any smoke-created test-company load.
    - Record smoke route, tester role, environment, result, and created load id without exposing credentials.
