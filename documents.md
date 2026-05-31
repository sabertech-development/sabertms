# Documents Completion Tasks

1. [ ] Add photo evidence rules.
    - Tie photos to load stop, tracking event, OS&D, claim, detention, or accessorial proof.
    - Require evidence type and linked record.
    - Audit photo evidence upload and review.

2. [ ] Add document quality checks.
    - Flag unreadable scans, missing pages, wrong document type, blank files, and low-confidence OCR.
    - Route quality failures to review.
    - Store quality score and failure reason.

3. [ ] Add human review assignment and SLA.
    - Assign review owner, due date, queue, and priority.
    - Escalate overdue review items.
    - Track review SLA state in table and inspector.

4. [ ] Add customer and carrier visibility controls.
    - Control whether a document is internal, customer-visible, carrier-visible, driver-visible, accounting-only, or compliance-only.
    - Enforce visibility in preview, download, sharing, and API responses.
    - Add tests for visibility gates.

5. [ ] Add document request workflow.
    - Request missing documents from carrier, customer, driver, or internal user.
    - Track request recipient, channel, timestamp, actor, and response state.
    - Link received documents back to the request.

6. [ ] Add request reminder rules.
    - Send reminders for missing POD, invoice, claim support, insurance, W-9, and compliance documents.
    - Rate-limit reminders.
    - Audit reminder delivery.

7. [ ] Add inbound matching confidence.
    - Show match confidence for inbound documents.
    - Auto-link only above configured confidence threshold.
    - Require review below threshold.

8. [ ] Add conflict resolution.
    - Resolve when one document matches multiple loads, customers, carriers, invoices, or claims.
    - Record selected match and reason.
    - Audit conflict resolution.

9. [ ] Add document correction workflow.
    - Track corrected version, original rejected version, reason, and who supplied correction.
    - Preserve rejected originals.
    - Link correction requests to corrected uploads.

10. [ ] Add purge workflow.
    - Hard-delete only after retention, legal hold, permission, and company scope checks.
    - Require purge reason and elevated permission.
    - Audit purge decisions.

11. [ ] Add export controls.
    - Export selected documents and metadata when permitted.
    - Enforce visibility, retention, legal hold, and company scope.
    - Audit every export.

12. [ ] Add document observability.
    - Track upload failures, scan failures, OCR failures, preview errors, storage errors, sync failures, and external share failures.
    - Emit structured logs for document operations.
    - Add alert thresholds for repeated failures.

13. [ ] Add documents release acceptance checklist.
    - Define production-ready acceptance criteria for the Documents tab.
    - Include route docs, tests, permissions, migrations, audit, storage, scan, OCR, retention, legal hold, preview, download, and smoke checks.
    - Block release until every acceptance item is verified.

14. [ ] Add document intake inbox.
    - Show email, upload, STLoads, EDI, portal, generated, and API documents before matching or review.
    - Preserve source, received time, sender, and import status.
    - Route unmatched or low-confidence documents to review.

15. [ ] Add drag-and-drop multi-upload.
    - Support batch upload with per-file classification and validation.
    - Show progress, scan state, and failure state per file.
    - Allow operators to link each file before final submit.

16. [ ] Add folder and tag model.
    - Support controlled tags for Billing, Claims, Compliance, Carrier Setup, Customer Docs, and Load Docs.
    - Prevent uncontrolled free-form tag drift.
    - Support filtering by tag.

17. [ ] Add document relationship graph.
    - Show how a document connects to loads, invoices, claims, tasks, carriers, customers, and tracking events.
    - Keep graph data permission-gated.
    - Link graph nodes to their records.

18. [ ] Add document timeline.
    - Show chronological document events, reviews, versions, links, shares, downloads, and custody changes.
    - Include actor, timestamp, operation, and result.
    - Support filtering timeline events.

19. [ ] Add document compare.
    - Compare two versions or likely duplicates side by side.
    - Highlight metadata and page differences.
    - Keep compare actions permission-gated.

20. [ ] Add PDF page operations.
    - Rotate pages, reorder pages, remove blank pages, and mark page ranges by document type.
    - Preserve original file immutability.
    - Store page operation history.

21. [ ] Add annotation and redline workflow.
    - Allow permitted internal annotations without changing the original file.
    - Keep annotations internal unless explicitly published.
    - Audit annotation create, edit, delete, and resolve actions.

22. [ ] Add customer and carrier portal publish controls.
    - Publish or unpublish documents to external portals.
    - Validate visibility, scan state, retention, and company scope before publish.
    - Audit portal publish and unpublish actions.

23. [ ] Add document request templates.
    - Add controlled request messages for missing POD, invoice, W-9, insurance, claim support, and compliance documents.
    - Gate template use by recipient type.
    - Audit request template sends.

24. [ ] Add auto-classification rules.
    - Classify by sender, file name, OCR text, load number, carrier, customer, or source.
    - Store classification confidence and rule id.
    - Route low-confidence classifications to review.

25. [ ] Add barcode and QR recognition.
    - Read BOL, PRO, load number, and reference codes from scanned documents.
    - Store recognized values with confidence.
    - Use recognized values for matching when confidence is high enough.

26. [ ] Add compliance validation rules.
    - Validate insurance certificates, W-9s, authority documents, and carrier packets against required fields.
    - Surface missing, expired, or invalid compliance fields.
    - Block compliance-ready state until validation passes.

27. [ ] Add billing packet readiness.
    - Build billing packet status separate from individual document status.
    - Verify required billing documents, approvals, and accessorial proof.
    - Block accounting handoff until packet is ready.

28. [ ] Add claims packet readiness.
    - Build claims packet status with required evidence, deadlines, and carrier/customer visibility.
    - Verify photos, POD, OS&D notes, claim forms, invoices, and correspondence.
    - Block claim submission until packet requirements are met.

29. [ ] Add document subscription events.
    - Emit events when documents are uploaded, approved, rejected, expired, shared, archived, deleted, or billing-ready.
    - Include document id, linked records, actor, timestamp, and event type.
    - Add tests for emitted event payloads.

30. [ ] Add document webhook contract.
    - Notify integrated systems when important document states change.
    - Sign webhook payloads.
    - Track delivery state, retries, and failures.

31. [ ] Add data migration and import.
    - Import legacy document metadata and object references without duplicating files.
    - Validate imported links, hashes, and source references.
    - Record migration batch id and audit history.

32. [ ] Add storage lifecycle policy.
    - Move old documents to lower-cost storage while preserving legal and operational access.
    - Respect retention and legal hold rules.
    - Audit lifecycle transitions.

33. [ ] Add disaster recovery restore drill.
    - Test restoring document metadata and object files together.
    - Verify hashes, links, permissions, and audit history after restore.
    - Document restore runbook and acceptance criteria.