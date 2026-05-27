# Load Boards Legal and Compliance Controls

Document: `docs/loadboards-legal-compliance-controls.md`

Load Boards legal and compliance controls define externally shareable fields, approval-required fields, and never-published fields for outbound load board actions. Backend contract `load_board_legal_compliance_controls(` classifies what can be sent through `POST /api/loadboard/stloads/push?load_id={load_id}`, `POST /api/loadboard/stloads/queue?load_id={load_id}`, `POST /api/loadboard/stloads/requeue?load_id={load_id}`, and `POST /api/loadboard/loads/bulk`.

Externally shareable fields are limited to load number, origin city and state, destination city and state, equipment type, weight, pickup window, delivery window, and public contact method.

Approval-required fields include exact pickup address, exact delivery address, visible rate, customer name, commodity details, hazmat details, temperature requirements, and accessorial instructions.

Never-published fields include customer contract text, internal rate math, margin, carrier cost, private notes, credentials, tokens, raw provider payloads, legal notes, and claim strategy.

Audit events are `loadboard_external_share_allowed`, `loadboard_external_share_approval_required`, and `loadboard_external_share_blocked`. This adds no backend route. STLoads remains the load board of record.
