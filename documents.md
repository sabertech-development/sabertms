# Documents Completion Tasks

1. [ ] Add approval and rejection workflow.
    - Approve, reject, request correction, or mark duplicate.
    - Require reason for rejection and correction requests.
    - Record actor and timestamp for every review decision.

2. [ ] Add document preview.
    - Preview PDF and image documents in-app.
    - Keep preview permission-gated.
    - Show a safe unavailable state for unsupported preview types.

3. [ ] Add download controls.
    - Gate download by permission.
    - Enforce scan, retention, legal hold, and company scope checks.
    - Audit every download.

4. [ ] Add document search.
    - Search by load number, document type, customer, carrier, date, source, status, owner, and text metadata.
    - Preserve search state in the URL.
    - Add tests for supported filters and invalid filters.

5. [ ] Add document linking.
    - Link one document to multiple loads, tasks, invoices, claims, or tracking events when valid.
    - Prevent invalid cross-company links.
    - Audit link and unlink actions.

6. [ ] Add document versioning.
    - Preserve new versions when documents are replaced or corrected.
    - Keep version history with actor, timestamp, reason, and source.
    - Allow viewing prior versions when permitted.

7. [ ] Add duplicate detection.
    - Detect duplicates by file hash, load, document type, and metadata.
    - Surface likely duplicates before upload completion.
    - Allow permitted users to mark duplicate with reason.

8. [ ] Add OCR and text extraction.
    - Extract searchable text where allowed.
    - Store extraction status and failure reason.
    - Keep extracted text permission-gated and redacted when needed.

9. [ ] Add sensitive data redaction.
    - Redact internal notes, credentials, private contact data, payment details, and restricted compliance data.
    - Apply redaction before preview, download, OCR display, and external sharing where required.
    - Add tests for restricted field handling.

10. [ ] Add expiration tracking.
    - Track expiring insurance, authority, W-9, certificates, and compliance documents.
    - Show expired and upcoming expiration states.
    - Trigger tasks or alerts when configured.

11. [ ] Add retention policy.
    - Apply retention rules by document type, customer, carrier, and legal hold state.
    - Prevent purge before retention is satisfied.
    - Audit retention decisions.

12. [ ] Add legal hold.
    - Prevent deletion or purge when legal hold is active.
    - Show legal hold state and reason to permitted users.
    - Audit legal hold placement and release.

13. [ ] Add delete and archive workflow.
    - Soft-delete or archive documents when permitted.
    - Require reason for delete and archive actions.
    - Support restore when policy allows.

14. [ ] Add external source capture.
    - Record whether a document came from upload, email, EDI, STLoads, carrier portal, customer portal, generated template, or API.
    - Preserve external source id and received timestamp.
    - Show source in table and inspector.

15. [ ] Add email ingestion contract.
    - Accept inbound email attachments.
    - Route unmatched attachments to review.
    - Match attachments to loads, carriers, customers, invoices, or claims when confidence is high enough.

16. [ ] Add STLoads document sync.
    - Sync relevant load-board documents from STLoads.
    - Avoid duplicate records.
    - Preserve STLoads source ids and sync timestamps.

17. [ ] Add billing handoff.
    - Expose approved POD, rate confirmation, accessorial proof, invoice, and supporting documents to accounting workflows.
    - Block billing handoff when required documents are missing or rejected.
    - Audit every billing handoff.

18. [ ] Add compliance handoff.
    - Expose carrier and customer compliance documents to compliance screens.
    - Track approved, expired, missing, and rejected compliance states.
    - Prevent restricted compliance documents from appearing in unrelated workflows.

19. [ ] Add document notes.
    - Allow controlled review notes.
    - Prevent internal notes from leaking to external users.
    - Audit note create, edit, and delete actions.

20. [ ] Add bulk actions.
    - Bulk approve, reject, assign owner, download, archive, or request correction when permitted.
    - Validate each selected document independently.
    - Report partial success and partial failure clearly.

21. [ ] Add document inspector panel.
    - Show selected document metadata, linked records, versions, audit, review history, and available actions.
    - Keep action availability permission-gated.
    - Avoid placeholder text when no record is selected.

22. [ ] Add document audit trail.
    - Audit upload, preview, download, approve, reject, correction request, version change, link, unlink, archive, delete, restore, and purge.
    - Include actor, route, operation, document id, linked records, timestamp, and correlation id.
    - Redact sensitive values from audit output.

23. [ ] Record document routes in apiroutes.md.
    - Document list, upload, preview, download, approve, reject, correction, duplicate, link, unlink, version, OCR, archive, delete, restore, purge, email ingestion, STLoads sync, billing handoff, compliance handoff, notes, bulk actions, and audit routes.
    - Include required permissions, request fields, response fields, stable errors, and audit requirements.
    - Keep route documentation current as tasks are completed.

24. [ ] Add document permission model.
    - Separate view, upload, preview, download, approve, reject, delete, archive, restore, purge, OCR, link, export, and admin permissions.
    - Enforce permissions in UI and backend contracts.
    - Add tests for permission gates.

25. [ ] Add saved views.
    - Add Missing Required, Needs Review, Rejected, Expiring, Legal Hold, Billing Ready, Billing Hold, Compliance, STLoads Sync, Email Intake, and Archived views.
    - Save user-specific view state.
    - Keep views free of demo data.

26. [ ] Add document health and status model.
    - Compute Ready, Needs Review, Missing Data, Scan Pending, Scan Failed, Rejected, Expired, Legal Hold, Archived, and Deleted states.
    - Use status consistently in table, inspector, filters, and API responses.
    - Add tests for health state classification.

27. [ ] Add chain of custody.
    - Track every handler and custody change for compliance-heavy documents.
    - Store actor, timestamp, action, source, and destination.
    - Audit custody changes.

28. [ ] Add file hash and immutability.
    - Store hash, original filename, byte size, content type, and immutable original object reference.
    - Prevent mutation of original uploaded file bytes.
    - Use versions or derived files for corrections and redactions.

29. [ ] Add storage backend contract.
    - Define object storage bucket, object key, signed URL policy, encryption, and object metadata.
    - Keep storage keys tenant-scoped.
    - Add stable errors for storage failures.

30. [ ] Add signed URL expiration.
    - Generate preview and download links that expire.
    - Scope signed URLs to one user, session, and document action.
    - Audit signed URL creation.

31. [ ] Add watermarking.
    - Apply internal, duplicate, void, archived, legal hold, and customer copy watermarks.
    - Apply watermarks based on document state and recipient.
    - Prevent external sharing when internal-only watermark applies.

32. [ ] Add external sharing workflow.
    - Send documents to customer, carrier, driver, accounting, compliance, or claims recipients when permitted.
    - Record recipient, delivery state, sent timestamp, actor, and message id.
    - Audit every external share.

33. [ ] Add document package creation.
    - Bundle multiple documents into a packet for billing, claims, carrier onboarding, or customer requests.
    - Preserve package order and metadata.
    - Audit package generation and download.

34. [ ] Add document split and merge.
    - Split uploaded PDFs into separate controlled documents.
    - Merge multiple documents into one controlled packet.
    - Preserve source document references.

35. [ ] Add image and photo metadata.
    - Capture location, timestamp, source, uploader, and EXIF policy for photos.
    - Strip or preserve EXIF according to policy.
    - Show photo metadata in the inspector.

36. [ ] Add photo evidence rules.
    - Tie photos to load stop, tracking event, OS&D, claim, detention, or accessorial proof.
    - Require evidence type and linked record.
    - Audit photo evidence upload and review.

37. [ ] Add document quality checks.
    - Flag unreadable scans, missing pages, wrong document type, blank files, and low-confidence OCR.
    - Route quality failures to review.
    - Store quality score and failure reason.

38. [ ] Add human review assignment and SLA.
    - Assign review owner, due date, queue, and priority.
    - Escalate overdue review items.
    - Track review SLA state in table and inspector.

39. [ ] Add customer and carrier visibility controls.
    - Control whether a document is internal, customer-visible, carrier-visible, driver-visible, accounting-only, or compliance-only.
    - Enforce visibility in preview, download, sharing, and API responses.
    - Add tests for visibility gates.

40. [ ] Add document request workflow.
    - Request missing documents from carrier, customer, driver, or internal user.
    - Track request recipient, channel, timestamp, actor, and response state.
    - Link received documents back to the request.

41. [ ] Add request reminder rules.
    - Send reminders for missing POD, invoice, claim support, insurance, W-9, and compliance documents.
    - Rate-limit reminders.
    - Audit reminder delivery.

42. [ ] Add inbound matching confidence.
    - Show match confidence for inbound documents.
    - Auto-link only above configured confidence threshold.
    - Require review below threshold.

43. [ ] Add conflict resolution.
    - Resolve when one document matches multiple loads, customers, carriers, invoices, or claims.
    - Record selected match and reason.
    - Audit conflict resolution.

44. [ ] Add document correction workflow.
    - Track corrected version, original rejected version, reason, and who supplied correction.
    - Preserve rejected originals.
    - Link correction requests to corrected uploads.

45. [ ] Add purge workflow.
    - Hard-delete only after retention, legal hold, permission, and company scope checks.
    - Require purge reason and elevated permission.
    - Audit purge decisions.

46. [ ] Add export controls.
    - Export selected documents and metadata when permitted.
    - Enforce visibility, retention, legal hold, and company scope.
    - Audit every export.

47. [ ] Add document observability.
    - Track upload failures, scan failures, OCR failures, preview errors, storage errors, sync failures, and external share failures.
    - Emit structured logs for document operations.
    - Add alert thresholds for repeated failures.

48. [ ] Add documents release acceptance checklist.
    - Define production-ready acceptance criteria for the Documents tab.
    - Include route docs, tests, permissions, migrations, audit, storage, scan, OCR, retention, legal hold, preview, download, and smoke checks.
    - Block release until every acceptance item is verified.

49. [ ] Add document intake inbox.
    - Show email, upload, STLoads, EDI, portal, generated, and API documents before matching or review.
    - Preserve source, received time, sender, and import status.
    - Route unmatched or low-confidence documents to review.

50. [ ] Add drag-and-drop multi-upload.
    - Support batch upload with per-file classification and validation.
    - Show progress, scan state, and failure state per file.
    - Allow operators to link each file before final submit.

51. [ ] Add folder and tag model.
    - Support controlled tags for Billing, Claims, Compliance, Carrier Setup, Customer Docs, and Load Docs.
    - Prevent uncontrolled free-form tag drift.
    - Support filtering by tag.

52. [ ] Add document relationship graph.
    - Show how a document connects to loads, invoices, claims, tasks, carriers, customers, and tracking events.
    - Keep graph data permission-gated.
    - Link graph nodes to their records.

53. [ ] Add document timeline.
    - Show chronological document events, reviews, versions, links, shares, downloads, and custody changes.
    - Include actor, timestamp, operation, and result.
    - Support filtering timeline events.

54. [ ] Add document compare.
    - Compare two versions or likely duplicates side by side.
    - Highlight metadata and page differences.
    - Keep compare actions permission-gated.

55. [ ] Add PDF page operations.
    - Rotate pages, reorder pages, remove blank pages, and mark page ranges by document type.
    - Preserve original file immutability.
    - Store page operation history.

56. [ ] Add annotation and redline workflow.
    - Allow permitted internal annotations without changing the original file.
    - Keep annotations internal unless explicitly published.
    - Audit annotation create, edit, delete, and resolve actions.

57. [ ] Add customer and carrier portal publish controls.
    - Publish or unpublish documents to external portals.
    - Validate visibility, scan state, retention, and company scope before publish.
    - Audit portal publish and unpublish actions.

58. [ ] Add document request templates.
    - Add controlled request messages for missing POD, invoice, W-9, insurance, claim support, and compliance documents.
    - Gate template use by recipient type.
    - Audit request template sends.

59. [ ] Add auto-classification rules.
    - Classify by sender, file name, OCR text, load number, carrier, customer, or source.
    - Store classification confidence and rule id.
    - Route low-confidence classifications to review.

60. [ ] Add barcode and QR recognition.
    - Read BOL, PRO, load number, and reference codes from scanned documents.
    - Store recognized values with confidence.
    - Use recognized values for matching when confidence is high enough.

61. [ ] Add compliance validation rules.
    - Validate insurance certificates, W-9s, authority documents, and carrier packets against required fields.
    - Surface missing, expired, or invalid compliance fields.
    - Block compliance-ready state until validation passes.

62. [ ] Add billing packet readiness.
    - Build billing packet status separate from individual document status.
    - Verify required billing documents, approvals, and accessorial proof.
    - Block accounting handoff until packet is ready.

63. [ ] Add claims packet readiness.
    - Build claims packet status with required evidence, deadlines, and carrier/customer visibility.
    - Verify photos, POD, OS&D notes, claim forms, invoices, and correspondence.
    - Block claim submission until packet requirements are met.

64. [ ] Add document subscription events.
    - Emit events when documents are uploaded, approved, rejected, expired, shared, archived, deleted, or billing-ready.
    - Include document id, linked records, actor, timestamp, and event type.
    - Add tests for emitted event payloads.

65. [ ] Add document webhook contract.
    - Notify integrated systems when important document states change.
    - Sign webhook payloads.
    - Track delivery state, retries, and failures.

66. [ ] Add data migration and import.
    - Import legacy document metadata and object references without duplicating files.
    - Validate imported links, hashes, and source references.
    - Record migration batch id and audit history.

67. [ ] Add storage lifecycle policy.
    - Move old documents to lower-cost storage while preserving legal and operational access.
    - Respect retention and legal hold rules.
    - Audit lifecycle transitions.

68. [ ] Add disaster recovery restore drill.
    - Test restoring document metadata and object files together.
    - Verify hashes, links, permissions, and audit history after restore.
    - Document restore runbook and acceptance criteria.
