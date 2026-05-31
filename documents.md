# Documents Completion Tasks

1. [ ] Add expiration tracking.
    - Track expiring insurance, authority, W-9, certificates, and compliance documents.
    - Show expired and upcoming expiration states.
    - Trigger tasks or alerts when configured.

2. [ ] Add retention policy.
    - Apply retention rules by document type, customer, carrier, and legal hold state.
    - Prevent purge before retention is satisfied.
    - Audit retention decisions.

3. [ ] Add legal hold.
    - Prevent deletion or purge when legal hold is active.
    - Show legal hold state and reason to permitted users.
    - Audit legal hold placement and release.

4. [ ] Add delete and archive workflow.
    - Soft-delete or archive documents when permitted.
    - Require reason for delete and archive actions.
    - Support restore when policy allows.

5. [ ] Add external source capture.
    - Record whether a document came from upload, email, EDI, STLoads, carrier portal, customer portal, generated template, or API.
    - Preserve external source id and received timestamp.
    - Show source in table and inspector.

6. [ ] Add email ingestion contract.
    - Accept inbound email attachments.
    - Route unmatched attachments to review.
    - Match attachments to loads, carriers, customers, invoices, or claims when confidence is high enough.

7. [ ] Add STLoads document sync.
    - Sync relevant load-board documents from STLoads.
    - Avoid duplicate records.
    - Preserve STLoads source ids and sync timestamps.

8. [ ] Add billing handoff.
    - Expose approved POD, rate confirmation, accessorial proof, invoice, and supporting documents to accounting workflows.
    - Block billing handoff when required documents are missing or rejected.
    - Audit every billing handoff.

9. [ ] Add compliance handoff.
    - Expose carrier and customer compliance documents to compliance screens.
    - Track approved, expired, missing, and rejected compliance states.
    - Prevent restricted compliance documents from appearing in unrelated workflows.

10. [ ] Add document notes.
    - Allow controlled review notes.
    - Prevent internal notes from leaking to external users.
    - Audit note create, edit, and delete actions.

11. [ ] Add bulk actions.
    - Bulk approve, reject, assign owner, download, archive, or request correction when permitted.
    - Validate each selected document independently.
    - Report partial success and partial failure clearly.

12. [ ] Add document inspector panel.
    - Show selected document metadata, linked records, versions, audit, review history, and available actions.
    - Keep action availability permission-gated.
    - Avoid placeholder text when no record is selected.

13. [ ] Add document audit trail.
    - Audit upload, preview, download, approve, reject, correction request, version change, link, unlink, archive, delete, restore, and purge.
    - Include actor, route, operation, document id, linked records, timestamp, and correlation id.
    - Redact sensitive values from audit output.

14. [ ] Record document routes in apiroutes.md.
    - Document list, upload, preview, download, approve, reject, correction, duplicate, link, unlink, version, OCR, archive, delete, restore, purge, email ingestion, STLoads sync, billing handoff, compliance handoff, notes, bulk actions, and audit routes.
    - Include required permissions, request fields, response fields, stable errors, and audit requirements.
    - Keep route documentation current as tasks are completed.

15. [ ] Add document permission model.
    - Separate view, upload, preview, download, approve, reject, delete, archive, restore, purge, OCR, link, export, and admin permissions.
    - Enforce permissions in UI and backend contracts.
    - Add tests for permission gates.

16. [ ] Add saved views.
    - Add Missing Required, Needs Review, Rejected, Expiring, Legal Hold, Billing Ready, Billing Hold, Compliance, STLoads Sync, Email Intake, and Archived views.
    - Save user-specific view state.
    - Keep views free of demo data.

17. [ ] Add document health and status model.
    - Compute Ready, Needs Review, Missing Data, Scan Pending, Scan Failed, Rejected, Expired, Legal Hold, Archived, and Deleted states.
    - Use status consistently in table, inspector, filters, and API responses.
    - Add tests for health state classification.

18. [ ] Add chain of custody.
    - Track every handler and custody change for compliance-heavy documents.
    - Store actor, timestamp, action, source, and destination.
    - Audit custody changes.

19. [ ] Add file hash and immutability.
    - Store hash, original filename, byte size, content type, and immutable original object reference.
    - Prevent mutation of original uploaded file bytes.
    - Use versions or derived files for corrections and redactions.

20. [ ] Add storage backend contract.
    - Define object storage bucket, object key, signed URL policy, encryption, and object metadata.
    - Keep storage keys tenant-scoped.
    - Add stable errors for storage failures.

21. [ ] Add signed URL expiration.
    - Generate preview and download links that expire.
    - Scope signed URLs to one user, session, and document action.
    - Audit signed URL creation.

22. [ ] Add watermarking.
    - Apply internal, duplicate, void, archived, legal hold, and customer copy watermarks.
    - Apply watermarks based on document state and recipient.
    - Prevent external sharing when internal-only watermark applies.

23. [ ] Add external sharing workflow.
    - Send documents to customer, carrier, driver, accounting, compliance, or claims recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external share.

24. [ ] Add document package creation.
    - Bundle multiple documents into a packet for billing, claims, carrier onboarding, or customer requests.
    - Preserve package order and metadata.
    - Audit package generation and download.

25. [ ] Add document split and merge.
    - Split uploaded PDFs into separate controlled documents.
    - Merge multiple documents into one controlled packet.
    - Preserve source document references.

26. [ ] Add image and photo metadata.
    - Capture location, timestamp, source, uploader, and EXIF policy for photos.
    - Strip or preserve EXIF according to policy.
    - Show photo metadata in the inspector.

27. [ ] Add photo evidence rules.
    - Tie photos to load stop, tracking event, OS&D, claim, detention, or accessorial proof.
    - Require evidence type and linked record.
    - Audit photo evidence upload and review.

28. [ ] Add document quality checks.
    - Flag unreadable scans, missing pages, wrong document type, blank files, and low-confidence OCR.
    - Route quality failures to review.
    - Store quality score and failure reason.

29. [ ] Add human review assignment and SLA.
    - Assign review owner, due date, queue, and priority.
    - Escalate overdue review items.
    - Track review SLA state in table and inspector.

30. [ ] Add customer and carrier visibility controls.
    - Control whether a document is internal, customer-visible, carrier-visible, driver-visible, accounting-only, or compliance-only.
    - Enforce visibility in preview, download, sharing, and API responses.
    - Add tests for visibility gates.

31. [ ] Add document request workflow.
    - Request missing documents from carrier, customer, driver, or internal user.
    - Track request recipient, channel, timestamp, actor, and response state.
    - Link received documents back to the request.

32. [ ] Add request reminder rules.
    - Send reminders for missing POD, invoice, claim support, insurance, W-9, and compliance documents.
    - Rate-limit reminders.
    - Audit reminder delivery.

33. [ ] Add inbound matching confidence.
    - Show match confidence for inbound documents.
    - Auto-link only above configured confidence threshold.
    - Require review below threshold.

34. [ ] Add conflict resolution.
    - Resolve when one document matches multiple loads, customers, carriers, invoices, or claims.
    - Record selected match and reason.
    - Audit conflict resolution.

35. [ ] Add document correction workflow.
    - Track corrected version, original rejected version, reason, and who supplied correction.
    - Preserve rejected originals.
    - Link correction requests to corrected uploads.

36. [ ] Add purge workflow.
    - Hard-delete only after retention, legal hold, permission, and company scope checks.
    - Require purge reason and elevated permission.
    - Audit purge decisions.

37. [ ] Add export controls.
    - Export selected documents and metadata when permitted.
    - Enforce visibility, retention, legal hold, and company scope.
    - Audit every export.

38. [ ] Add document observability.
    - Track upload failures, scan failures, OCR failures, preview errors, storage errors, sync failures, and external share failures.
    - Emit structured logs for document operations.
    - Add alert thresholds for repeated failures.

39. [ ] Add documents release acceptance checklist.
    - Define production-ready acceptance criteria for the Documents tab.
    - Include route docs, tests, permissions, migrations, audit, storage, scan, OCR, retention, legal hold, preview, download, and smoke checks.
    - Block release until every acceptance item is verified.

40. [ ] Add document intake inbox.
    - Show email, upload, STLoads, EDI, portal, generated, and API documents before matching or review.
    - Preserve source, received time, sender, and import status.
    - Route unmatched or low-confidence documents to review.

41. [ ] Add drag-and-drop multi-upload.
    - Support batch upload with per-file classification and validation.
    - Show progress, scan state, and failure state per file.
    - Allow operators to link each file before final submit.

42. [ ] Add folder and tag model.
    - Support controlled tags for Billing, Claims, Compliance, Carrier Setup, Customer Docs, and Load Docs.
    - Prevent uncontrolled free-form tag drift.
    - Support filtering by tag.

43. [ ] Add document relationship graph.
    - Show how a document connects to loads, invoices, claims, tasks, carriers, customers, and tracking events.
    - Keep graph data permission-gated.
    - Link graph nodes to their records.

44. [ ] Add document timeline.
    - Show chronological document events, reviews, versions, links, shares, downloads, and custody changes.
    - Include actor, timestamp, operation, and result.
    - Support filtering timeline events.

45. [ ] Add document compare.
    - Compare two versions or likely duplicates side by side.
    - Highlight metadata and page differences.
    - Keep compare actions permission-gated.

46. [ ] Add PDF page operations.
    - Rotate pages, reorder pages, remove blank pages, and mark page ranges by document type.
    - Preserve original file immutability.
    - Store page operation history.

47. [ ] Add annotation and redline workflow.
    - Allow permitted internal annotations without changing the original file.
    - Keep annotations internal unless explicitly published.
    - Audit annotation create, edit, delete, and resolve actions.

48. [ ] Add customer and carrier portal publish controls.
    - Publish or unpublish documents to external portals.
    - Validate visibility, scan state, retention, and company scope before publish.
    - Audit portal publish and unpublish actions.

49. [ ] Add document request templates.
    - Add controlled request messages for missing POD, invoice, W-9, insurance, claim support, and compliance documents.
    - Gate template use by recipient type.
    - Audit request template sends.

50. [ ] Add auto-classification rules.
    - Classify by sender, file name, OCR text, load number, carrier, customer, or source.
    - Store classification confidence and rule id.
    - Route low-confidence classifications to review.

51. [ ] Add barcode and QR recognition.
    - Read BOL, PRO, load number, and reference codes from scanned documents.
    - Store recognized values with confidence.
    - Use recognized values for matching when confidence is high enough.

52. [ ] Add compliance validation rules.
    - Validate insurance certificates, W-9s, authority documents, and carrier packets against required fields.
    - Surface missing, expired, or invalid compliance fields.
    - Block compliance-ready state until validation passes.

53. [ ] Add billing packet readiness.
    - Build billing packet status separate from individual document status.
    - Verify required billing documents, approvals, and accessorial proof.
    - Block accounting handoff until packet is ready.

54. [ ] Add claims packet readiness.
    - Build claims packet status with required evidence, deadlines, and carrier/customer visibility.
    - Verify photos, POD, OS&D notes, claim forms, invoices, and correspondence.
    - Block claim submission until packet requirements are met.

55. [ ] Add document subscription events.
    - Emit events when documents are uploaded, approved, rejected, expired, shared, archived, deleted, or billing-ready.
    - Include document id, linked records, actor, timestamp, and event type.
    - Add tests for emitted event payloads.

56. [ ] Add document webhook contract.
    - Notify integrated systems when important document states change.
    - Sign webhook payloads.
    - Track delivery state, retries, and failures.

57. [ ] Add data migration and import.
    - Import legacy document metadata and object references without duplicating files.
    - Validate imported links, hashes, and source references.
    - Record migration batch id and audit history.

58. [ ] Add storage lifecycle policy.
    - Move old documents to lower-cost storage while preserving legal and operational access.
    - Respect retention and legal hold rules.
    - Audit lifecycle transitions.

59. [ ] Add disaster recovery restore drill.
    - Test restoring document metadata and object files together.
    - Verify hashes, links, permissions, and audit history after restore.
    - Document restore runbook and acceptance criteria.
