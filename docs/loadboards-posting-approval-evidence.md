# Load Boards Posting Approval Evidence

Document: `docs/loadboards-posting-approval-evidence.md`

Load Boards posting approval evidence defines the required review evidence before public board handoff intent is created. Backend contract `load_board_posting_approval_evidence_requirements(` covers `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`.

Evidence sections are customer details, lane details, rate details, equipment details, and document visibility.

Customer details evidence includes customer posting policy and customer disclosure approval. Lane details evidence includes origin visibility and destination visibility. Rate details evidence includes rate visibility policy and rate approval reference. Equipment details evidence includes equipment type and special handling approval. Document visibility evidence includes public document list and restricted document review.

Audit events are `loadboard_posting_approval_evidence_recorded`, `loadboard_posting_approval_evidence_missing`, and `loadboard_posting_approval_evidence_blocked`. This adds no backend route. STLoads remains the load board of record.
