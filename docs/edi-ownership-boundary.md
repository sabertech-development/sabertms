# EDI Ownership Boundary Documentation

EDI ownership boundary documentation defines which Saber TMS tab owns each EDI-adjacent message family. STLoads remains the loadboard of record.

## Message Ownership

210 invoice messages belong to Accounting for invoice workflow, settlement checks, billing review, payment state, financial exceptions, and accounting route ownership. EDI / Tenders may parse and route 210 invoice messages only as a shared integration layer handoff when the message arrives through the EDI transport path. Documents owns stored invoice files and document evidence linked to a 210.

214 shipment status messages belong to Tracking for shipment status workflow, event display, exception handling, carrier/customer visibility, and tracking route ownership. EDI / Tenders may parse and route 214 shipment status messages only as a shared integration layer handoff when the message arrives through the EDI transport path.

EDI / Tenders owns inbound 204 tender workflow, outbound 990 tender responses, 997 acknowledgments, 999 acknowledgments, 824 application advice handling, EDI validation, EDI partner profile checks, EDI mapping history, and EDI retry evidence.

Documents owns file storage, file display, document audit history, and document retention for any EDI payload or generated document that must be retained as evidence.

## Responsibility Matrix

parsing is owned by the shared integration layer and routed to the destination tab owner after message type detection.

display is owned by the destination tab: Accounting for 210 invoice messages, Tracking for 214 shipment status messages, Documents for stored files, and EDI / Tenders for tender workflow evidence.

retry is owned by the route family that performs the resend or reprocess action. Tender response retry stays in EDI / Tenders. Tracking event retry stays in Tracking. Accounting invoice retry stays in Accounting.

audit is shared, but each tab must write audit records under its own route context and company scope.

monitoring is shared for transport health, then tab-owned for business workflow health.

route documentation must list the tab owner, route owner, source message type, destination workflow, and STLoads boundary for every EDI-adjacent route.

## Cross-Tab Route Dependencies

cross-tab route dependencies are:

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `GET /api/loadboard/loads/:id/tracking`
- `POST /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/accounting`
- `GET /api/loadboard/loads/:id/documents`

These dependencies must be recorded in apiroutes.md before route behavior changes. No tab may use EDI ownership to bypass auth, company scope, partner scope, permission checks, audit, idempotency, retention, or STLoads source-of-record boundaries.
