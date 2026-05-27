# EDI Tenders Completion Tasks

1. [ ] Add tender expiration auto-action rules.
    - Define whether expired tenders auto-reject, move to exception, require manual close, or remain visible by partner/customer rule.
    - Prevent unsafe auto-action when validation, pricing, capacity, or integration state is unresolved.
    - Audit every expiration auto-action and skipped auto-action.
    - Add tests for deadline and business-calendar behavior.

2. [ ] Add EDI sandbox and certification mode.
    - Support partner certification workflows separate from production traffic.
    - Mark sandbox tenders and messages clearly.
    - Prevent sandbox messages from creating production loads or production customer updates.
    - Track certification test cases, expected results, and partner signoff.

3. [ ] Add EDI mapping version history.
    - Track which map, parser, validator, and partner profile version processed each tender and response.
    - Preserve mapping version metadata in tender history.
    - Support comparison of parsed output across mapping versions during testing or replay.
    - Audit mapping activation, rollback, and replay usage.

4. [ ] Add 824 application advice handling.
    - Process partner 824 application advice messages when supported.
    - Distinguish syntax acknowledgments from business-level warnings and rejections.
    - Link 824 results to the related tender, response, or outbound message.
    - Surface 824 warnings and rejections in saved views, partner health, and audit history.

5. [ ] Add EDI ownership boundary documentation.
    - Define whether 210 invoice messages belong to Accounting, EDI / Tenders, Documents, or a shared integration layer.
    - Define whether 214 shipment status messages belong to Tracking, EDI / Tenders, or a shared integration layer.
    - Document ownership for parsing, display, retry, audit, monitoring, and route documentation.
    - Record cross-tab route dependencies in `apiroutes.md` or integration documentation.

6. [ ] Add VAN, SFTP, and API transport monitoring.
    - Monitor VAN mailbox, SFTP, AS2, API, webhook, and other configured EDI transport channels separately from business message processing.
    - Track connection failures, authentication failures, mailbox backlog, file pickup delays, API failures, and transport retry queues.
    - Link transport failures to affected partners and tenders.
    - Alert when transport health exceeds failure thresholds.

7. [ ] Add partner cutover plan.
    - Define steps for moving each trading partner from sandbox or certification to production.
    - Include credential validation, profile activation, test case signoff, monitoring window, rollback plan, and owner approval.
    - Prevent production traffic until required cutover checks pass.
    - Record cutover evidence and partner signoff.

8. [ ] Add production message reprocessing approval flow.
    - Require supervisor or admin approval before replaying or backfilling production EDI messages.
    - Show affected partner, message count, date range, message types, and risk before approval.
    - Audit approval, execution, skipped messages, conflicts, and failures.
    - Prevent unauthorized production reprocessing.

9. [ ] Add sanitized EDI test fixture library.
    - Store sanitized partner payload samples for 204, 990, 997, 999, 824, and other supported message types.
    - Include accepted, rejected, malformed, duplicate, partner-specific, and edge-case fixtures.
    - Prevent real credentials, customer secrets, driver data, financial secrets, and restricted payloads from entering fixtures.
    - Use fixtures in parser, validator, replay, and contract tests.

10. [ ] Add EDI parser fuzz and negative testing.
    - Test malformed segments, missing loops, bad date formats, invalid codes, duplicate control numbers, oversized payloads, unsupported message types, and partner-specific invalid combinations.
    - Verify parser failures are safe, logged, and routed to validation or dead-letter workflows.
    - Verify malformed payloads cannot bypass tenant, partner, or permission checks.
    - Add regression coverage for every critical parser failure mode.
