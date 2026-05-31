# Documents Completion Tasks

1. [ ] Add document health and status model.
    - Compute Ready, Needs Review, Missing Data, Scan Pending, Scan Failed, Rejected, Expired, Legal Hold, Archived, and Deleted states.
    - Use status consistently in table, inspector, filters, and API responses.
    - Add tests for health state classification.

2. [ ] Add chain of custody.
    - Track every handler and custody change for compliance-heavy documents.
    - Store actor, timestamp, action, source, and destination.
    - Audit custody changes.

3. [ ] Add file hash and immutability.
    - Store hash, original filename, byte size, content type, and immutable original object reference.
    - Prevent mutation of original uploaded file bytes.
    - Use versions or derived files for corrections and redactions.

4. [ ] Add storage backend contract.
    - Define object storage bucket, object key, signed URL policy, encryption, and object metadata.
    - Keep storage keys tenant-scoped.
    - Add stable errors for storage failures.

5. [ ] Add signed URL expiration.
    - Generate preview and download links that expire.
    - Scope signed URLs to one user, session, and document action.
    - Audit signed URL creation.

6. [ ] Add watermarking.
    - Apply internal, duplicate, void, archived, legal hold, and customer copy watermarks.
    - Apply watermarks based on document state and recipient.
    - Prevent external sharing when internal-only watermark applies.

7. [ ] Add external sharing workflow.
    - Send documents to customer, carrier, driver, accounting, compliance, or claims recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external share.

8. [ ] Add document package creation.
    - Bundle multiple documents into a packet for billing, claims, carrier onboarding, or customer requests.
    - Preserve package order and metadata.
    - Audit package generation and download.

9. [ ] Add document split and merge.
    - Split uploaded PDFs into separate controlled documents.
    - Merge multiple documents into one controlled packet.
    - Preserve source document references.

10. [ ] Add image and photo metadata.
    - Capture location, timestamp, source, uploader, and EXIF policy for photos.
    - Strip or preserve EXIF according to policy.
    - Show photo metadata in the inspector.

11. [ ] Add photo evidence rules.
    - Tie photos to load stop, tracking event, OS&D, claim, detention, or accessorial proof.
    - Require evidence type and linked record.
    - Audit photo evidence upload and review.

12. [ ] Add document quality checks.
    - Flag unreadable scans, missing pages, wrong document type, blank files, and low-confidence OCR.
    - Route quality failures to review.
    - Store quality score and failure reason.

13. [ ] Add human review assignment and SLA.
    - Assign review owner, due date, queue, and priority.
    - Escalate overdue review items.
    - Track review SLA state in table and inspector.

14. [ ] Add customer and carrier visibility controls.
    - Control whether a document is internal, customer-visible, carrier-visible, driver-visible, accounting-only, or compliance-only.
    - Enforce visibility in preview, download, sharing, and API responses.
    - Add tests for visibility gates.

15. [ ] Add document request workflow.
    - Request missing documents from carrier, customer, driver, or internal user.
    - Track request recipient, channel, timestamp, actor, and response state.
    - Link received documents back to the request.

16. [ ] Add request reminder rules.
    - Send reminders for missing POD, invoice, claim support, insurance, W-9, and compliance documents.
    - Rate-limit reminders.
    - Audit reminder delivery.

17. [ ] Add inbound matching confidence.
    - Show match confidence for inbound documents.
    - Auto-link only above configured confidence threshold.
    - Require review below threshold.

18. [ ] Add conflict resolution.
    - Resolve when one document matches multiple loads, customers, carriers, invoices, or claims.
    - Record selected match and reason.
    - Audit conflict resolution.

19. [ ] Add document correction workflow.
    - Track corrected version, original rejected version, reason, and who supplied correction.
    - Preserve rejected originals.
    - Link correction requests to corrected uploads.

20. [ ] Add purge workflow.
    - Hard-delete only after retention, legal hold, permission, and company scope checks.
    - Require purge reason and elevated permission.
    - Audit purge decisions.

21. [ ] Add export controls.
    - Export selected documents and metadata when permitted.
    - Enforce visibility, retention, legal hold, and company scope.
    - Audit every export.

22. [ ] Add document observability.
    - Track upload failures, scan failures, OCR failures, preview errors, storage errors, sync failures, and external share failures.
    - Emit structured logs for document operations.
    - Add alert thresholds for repeated failures.

23. [ ] Add documents release acceptance checklist.
    - Define production-ready acceptance criteria for the Documents tab.
    - Include route docs, tests, permissions, migrations, audit, storage, scan, OCR, retention, legal hold, preview, download, and smoke checks.
    - Block release until every acceptance item is verified.

24. [ ] Add document intake inbox.
    - Show email, upload, STLoads, EDI, portal, generated, and API documents before matching or review.
    - Preserve source, received time, sender, and import status.
    - Route unmatched or low-confidence documents to review.

25. [ ] Add drag-and-drop multi-upload.
    - Support batch upload with per-file classification and validation.
    - Show progress, scan state, and failure state per file.
    - Allow operators to link each file before final submit.

26. [ ] Add folder and tag model.
    - Support controlled tags for Billing, Claims, Compliance, Carrier Setup, Customer Docs, and Load Docs.
    - Prevent uncontrolled free-form tag drift.
    - Support filtering by tag.

27. [ ] Add document relationship graph.
    - Show how a document connects to loads, invoices, claims, tasks, carriers, customers, and tracking events.
    - Keep graph data permission-gated.
    - Link graph nodes to their records.

28. [ ] Add document timeline.
    - Show chronological document events, reviews, versions, links, shares, downloads, and custody changes.
    - Include actor, timestamp, operation, and result.
    - Support filtering timeline events.

29. [ ] Add document compare.
    - Compare two versions or likely duplicates side by side.
    - Highlight metadata and page differences.
    - Keep compare actions permission-gated.

30. [ ] Add PDF page operations.
    - Rotate pages, reorder pages, remove blank pages, and mark page ranges by document type.
    - Preserve original file immutability.
    - Store page operation history.

31. [ ] Add annotation and redline workflow.
    - Allow permitted internal annotations without changing the original file.
    - Keep annotations internal unless explicitly published.
    - Audit annotation create, edit, delete, and resolve actions.

32. [ ] Add customer and carrier portal publish controls.
    - Publish or unpublish documents to external portals.
    - Validate visibility, scan state, retention, and company scope before publish.
    - Audit portal publish and unpublish actions.

33. [ ] Add document request templates.
    - Add controlled request messages for missing POD, invoice, W-9, insurance, claim support, and compliance documents.
    - Gate template use by recipient type.
    - Audit request template sends.

34. [ ] Add auto-classification rules.
    - Classify by sender, file name, OCR text, load number, carrier, customer, or source.
    - Store classification confidence and rule id.
    - Route low-confidence classifications to review.

35. [ ] Add barcode and QR recognition.
    - Read BOL, PRO, load number, and reference codes from scanned documents.
    - Store recognized values with confidence.
    - Use recognized values for matching when confidence is high enough.

36. [ ] Add compliance validation rules.
    - Validate insurance certificates, W-9s, authority documents, and carrier packets against required fields.
    - Surface missing, expired, or invalid compliance fields.
    - Block compliance-ready state until validation passes.

37. [ ] Add billing packet readiness.
    - Build billing packet status separate from individual document status.
    - Verify required billing documents, approvals, and accessorial proof.
    - Block accounting handoff until packet is ready.

38. [ ] Add claims packet readiness.
    - Build claims packet status with required evidence, deadlines, and carrier/customer visibility.
    - Verify photos, POD, OS&D notes, claim forms, invoices, and correspondence.
    - Block claim submission until packet requirements are met.

39. [ ] Add document subscription events.
    - Emit events when documents are uploaded, approved, rejected, expired, shared, archived, deleted, or billing-ready.
    - Include document id, linked records, actor, timestamp, and event type.
    - Add tests for emitted event payloads.

40. [ ] Add document webhook contract.
    - Notify integrated systems when important document states change.
    - Sign webhook payloads.
    - Track delivery state, retries, and failures.

41. [ ] Add data migration and import.
    - Import legacy document metadata and object references without duplicating files.
    - Validate imported links, hashes, and source references.
    - Record migration batch id and audit history.

42. [ ] Add storage lifecycle policy.
    - Move old documents to lower-cost storage while preserving legal and operational access.
    - Respect retention and legal hold rules.
    - Audit lifecycle transitions.

43. [ ] Add disaster recovery restore drill.
    - Test restoring document metadata and object files together.
    - Verify hashes, links, permissions, and audit history after restore.
    - Document restore runbook and acceptance criteria.
