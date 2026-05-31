# Tracking retention policy

Tracking retention policy applies to Saber TMS tracking events, GPS pings, check calls, customer updates, exports, attachments, and audit rows used by the Tracking tab and tracking-owned API routes.

Align retention with company and compliance requirements. A legal hold, regulatory retention hold, customer dispute, carrier dispute, billing dispute, open claim, insurance review, document issue, security investigation, or unresolved STLoads reconciliation overrides normal cleanup. Held tracking data must not be deleted, anonymized, detached, compacted, or stripped of audit context until the hold is released and audited.

STLoads remains the loadboard of record. Tracking retention governs Saber TMS visibility and operator evidence only. It must not publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

| Class | Stored in | Standard retention | Hold behavior | Cleanup owner |
| --- | --- | --- | --- | --- |
| tracking events | `load_events` tracking event rows and tracking action payloads | 7 years after load close | Skip cleanup during legal hold, regulatory retention hold, claim, billing dispute, customer dispute, carrier dispute, insurance review, document issue, security investigation, or unresolved STLoads reconciliation. | database owner |
| GPS pings | tracking event payloads, provider sync metadata, future GPS ping tables | 2 years after load close, then aggregate or remove precise coordinates when no hold applies | Retain precise points while any legal, regulatory, claim, dispute, insurance, security, document, or STLoads reconciliation hold is active. | database owner |
| check calls | `load_events` check-call rows and related task evidence | 7 years after load close | Retain call notes and outcome evidence while legal hold, regulatory retention hold, claim, dispute, insurance review, or STLoads reconciliation remains open. | operations owner |
| customer updates | customer update event rows, delivery status, message metadata, and redacted message evidence | 7 years after load close | Retain customer-facing message evidence while legal hold, regulatory retention hold, customer dispute, billing dispute, claim, or insurance review remains open. | customer success owner |
| exports | export audit rows, selected filter metadata, CSV contract evidence, and selected-id evidence | 3 years for export metadata and audit evidence | Retain export audit evidence while legal hold, regulatory retention hold, claim, dispute, security investigation, or compliance review remains open. | compliance owner |
| attachments | tracking attachment metadata, document links, storage references, scan state, and download/remove audit evidence | 7 years after load close or the linked document retention window, whichever is longer | Retain attachment metadata and storage references while legal hold, regulatory retention hold, document issue, claim, dispute, insurance review, or STLoads reconciliation remains open. | document owner |
| audit rows | `search_audit_log`, load mutation audit events, export audit events, access audit rows, and cleanup evidence | 7 years minimum | Retain mutation, access, export, and cleanup audit rows while any related hold, dispute, claim, security investigation, or compliance review remains open. | compliance owner |

Cleanup must run outside normal request handling through a reviewed scheduled cleanup task, Code Engine job, or operations-controlled database job. The job must prove company scope, expired retention window, terminal load state, legal hold status, regulatory retention hold status, dispute and claim status, related document retention state, STLoads reconciliation status, batch size, dry-run evidence, approval evidence, and post-run audit evidence.

Prevent unauthorized hard deletion. No normal operator route may hard-delete tracking records, tracking events, GPS pings, check calls, customer updates, export evidence, attachments, or audit rows. Normal operator workflows may add corrective events, archive records from active views, suppress retry noise, or remove attachment visibility when policy allows, but destructive cleanup requires an approved retention job.

Route impact:

- `GET /api/loadboard/loads/tracking` reads retained tracking evidence and never deletes data.
- `GET /api/loadboard/loads/:id/tracking` reads retained tracking detail and never deletes data.
- `GET /api/loadboard/loads/:id/tracking/events` reads retained tracking event history and never deletes data.
- `GET /api/loadboard/loads/tracking/export` creates export audit evidence subject to the export retention window.
- `POST /api/loadboard/loads/:id/tracking/customer-updates` creates customer update evidence subject to the customer update retention window.
- `POST /api/loadboard/loads/:id/tracking/check-calls` creates check-call evidence subject to the check-call retention window.
- `POST /api/loadboard/loads/:id/tracking/gps/retry` creates retry and integration evidence subject to tracking event and audit retention windows.
- `DELETE /api/loadboard/loads/:id/tracking` - This route is not implemented.

Tracking retention is incomplete if retention windows, cleanup ownership, hold behavior, route impact, or hard-delete restrictions are undocumented.
