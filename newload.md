# New Load Completion Tasks

1. [ ] Add accessorial expectation entry.
    - Capture fuel, detention, layover, lumper, tolls, and other expected accessorials.
    - Keep billing fields permission-gated.
    - Validate currency and amount formats.
    - Preserve accessorial expectations for later accounting review.

2. [ ] Add margin preview.
    - Calculate preview only from explicit user-entered values.
    - Hide margin when the operator lacks financial permission.
    - Mark preview as non-posted until create succeeds.
    - Test empty and partial-rate behavior.

3. [ ] Add document requirement rules.
    - Load company/customer document requirement configuration.
    - Mark required, optional, and blocked document types.
    - Keep upload optional unless workflow rules require it.
    - Route post-create documents through documented document APIs.

4. [ ] Add review diff.
    - Show a compact review of entered identity, customer, lane, equipment, financial, carrier, and document values.
    - Highlight warnings and blockers separately.
    - Keep review values tied to draft state.
    - Avoid rendering blank rows in review.

5. [ ] Add unsaved-navigation protection.
    - Detect dirty drafts before leaving the New Load route.
    - Confirm explicit discard.
    - Preserve safe internal navigation within the authenticated session.
    - Clear protection after successful create or discard.

6. [ ] Add draft discard behavior.
    - Provide an explicit discard action.
    - Remove session draft state for the current operator.
    - Reset the form without creating a load record.
    - Add frontend tests for discard and recovery.

7. [ ] Add create success routing.
    - Route successful creates to `/loads/:load_id`.
    - Preserve created load id and load number in the success state.
    - Clear draft state only after confirmed backend success.
    - Add tests for success navigation.

8. [ ] Add create failure handling.
    - Preserve all entered values after failed create.
    - Surface safe error messages for validation, permission, conflict, rate limit, and backend errors.
    - Keep retry available for retryable failures.
    - Add tests for failed create state.

9. [ ] Add validation-only route support.
    - Wire validation checks to `POST /api/loadboard/loads/import/validate` when validating intake payloads.
    - Keep validation responses route-safe and machine-readable.
    - Do not create load records from validation-only calls.
    - Record route behavior in `apiroutes.md`.

10. [ ] Add template creation support.
    - Load templates from `GET /api/loadboard/loads/templates`.
    - Create from template through `POST /api/loadboard/loads/templates/:template_id/create-load`.
    - Preserve template source metadata.
    - Prevent unauthorized template use.

11. [ ] Add tender creation support.
    - Load available tenders from `GET /api/loadboard/loads/tenders`.
    - Accept tenders through `POST /api/loadboard/loads/tenders/:tender_id/accept`.
    - Reject tenders through `POST /api/loadboard/loads/tenders/:tender_id/reject`.
    - Prevent duplicate load creation from the same tender.

12. [ ] Add New Load observability.
    - Emit sanitized client events for open, validation, create attempt, create success, create failure, discard, and recover draft.
    - Include correlation id without exposing sensitive payload data.
    - Add backend audit events for create and intake actions.
    - Document event names and routes.

13. [ ] Add rate-limit behavior.
    - Return safe rate-limit responses from create and validation routes.
    - Preserve draft values after rate-limit responses.
    - Show retry timing when provided by the backend.
    - Add backend and frontend tests.

14. [ ] Add offline and degraded states.
    - Detect network failure during lookup, validation, and create.
    - Preserve entered values while offline.
    - Disable create only when backend submission cannot be trusted.
    - Avoid creating local fake load rows.

15. [ ] Add security review checklist.
    - Verify no credentials, tokens, or sensitive notes are logged.
    - Verify create payload sanitization and server-side authorization.
    - Verify financial fields and restricted customer data are permission-gated.
    - Record security review completion before production release.

16. [ ] Add New Load release runbook.
    - Document environment variables, routes, permissions, migrations, and smoke checks.
    - Include rollback criteria for create-route failures.
    - Include post-deploy checks for auth, create, detail redirect, and audit.
    - Keep runbook aligned with Code Engine deployment behavior.

17. [ ] Add New Load smoke test policy.
    - Define safe test-company payloads for `POST /api/loadboard/loads`.
    - Forbid production dummy loads, placeholder customers, fake carriers, and fake rates during smoke testing.
    - Require cleanup or archival instructions for any smoke-created test-company load.
    - Record smoke route, tester role, environment, result, and created load id without exposing credentials.
