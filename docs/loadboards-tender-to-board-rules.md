# Load Boards Tender-to-Board Rules

Document: `docs/loadboards-tender-to-board-rules.md`

Load Boards tender-to-board rules prevent posting private tender loads when the customer contract forbids public board exposure. Backend contract `load_board_tender_to_board_rules(` owns the private tender source list, customer contract blocks, blocked actions, required evidence, and audit events.

This adds no backend route. The rules apply to accepted tender loads before public board handoff intent is created.

## Route Surface

- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Private Tender Sources

- customer tender
- EDI tender
- API tender
- email tender

## Customer Contract Blocks

- no public board exposure
- private tender only
- customer approval required
- masked lane required
- no visible rate

## Blocked Actions

When a private tender source has a customer contract block, the backend blocks publish, queue, requeue, and bulk publish unless the contract allows a masked or approved public posting workflow.

## Required Evidence

- tender source
- customer contract rule
- public exposure decision
- approval reference
- masked posting profile

Audit events are `loadboard_tender_to_board_allowed`, `loadboard_tender_to_board_approval_required`, and `loadboard_tender_to_board_blocked`.

Blocked actions return plain English operator-safe reasons and create No STLoads side effect. The browser may show the tender-to-board decision, but it must not invent customer contract rules, approvals, or masked posting profiles.

STLoads remains the load board of record. Saber TMS tender-to-board rules only govern local handoff readiness and must not directly write STLoads database tables.
