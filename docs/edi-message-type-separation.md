# EDI message type separation

EDI message type separation defines ownership, parser, validator, workflow, and audit boundaries for the EDI message types used by Saber TMS. It adds no runtime route by itself.

STLoads remains the loadboard of record. Message type separation governs local Saber TMS EDI workflow and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes.

## message ownership

| Message type | Direction | Owner | Parser | Validator | Workflow | Audit path |
| --- | --- | --- | --- | --- | --- | --- |
| inbound 204 tenders | inbound | EDI / Tenders | 204 tender parser | partner 204 profile validator | create or update tender review state | `customer_tender_edi_204_received`, `customer_tender_edi_204_validated`, `customer_tender_edi_204_rejected` |
| outbound 990 responses | outbound | EDI / Tenders | 990 response builder | partner 990 response validator | send accept, reject, or response retry evidence | `customer_tender_edi_990_built`, `customer_tender_edi_990_sent`, `customer_tender_edi_990_failed` |
| 214 shipment status updates | inbound or outbound | Tracking | 214 status parser or builder | partner 214 profile validator | update tracking event workflow | `load_tracking_edi_214_received`, `load_tracking_edi_214_sent`, `load_tracking_edi_214_failed` |
| 997 acknowledgments | inbound or outbound | EDI / Tenders and integration transport | 997 acknowledgment parser or builder | partner acknowledgment validator | record accepted, accepted-with-errors, rejected, missing, or late acknowledgment state | `customer_tender_edi_997_received`, `customer_tender_edi_997_sent`, `customer_tender_edi_997_failed` |
| 999 acknowledgments | inbound or outbound | EDI / Tenders and integration transport | 999 acknowledgment parser or builder | partner acknowledgment validator | record implementation acknowledgment state | `customer_tender_edi_999_received`, `customer_tender_edi_999_sent`, `customer_tender_edi_999_failed` |

## Route Ownership

| Route | Message type ownership |
| --- | --- |
| `GET /api/loadboard/loads/tenders` | Reads inbound 204 tenders and related 990, 997, 999 state. |
| `GET /api/loadboard/loads/tenders/:tender_id` | Reads one inbound 204 tender and related response or acknowledgment state. |
| `GET /api/loadboard/loads/tenders/:tender_id/events` | Reads audit events for 204, 990, 997, 999, validation, replay, and load creation evidence. |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | Uses the inbound 204 tender contract and may produce outbound 990 accept response evidence. |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | Uses the inbound 204 tender contract and may produce outbound 990 reject response evidence. |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | Replays outbound 990 response work only. It must not parse a new 204 tender or create a 214 tracking event. |
| `POST /api/loadboard/loads/:id/tracking/events` | Owns 214 shipment status updates and must not accept tender decision payloads. |
| `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments` | Reads 997 acknowledgments and 999 acknowledgments tied to a tender or response. |
| `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments` | Ingests 997 acknowledgments and 999 acknowledgments through an integration-authenticated partner route. |

## Contract Separation Rules

- inbound 204 tenders must not be handled by the 990 response builder, 214 tracking workflow, or acknowledgment-only workflow.
- outbound 990 responses must not create tender rows unless linked to an existing company-scoped tender.
- 214 shipment status updates must route to Tracking and must not accept, reject, hold, retry, or create EDI tender responses.
- 997 acknowledgments and 999 acknowledgments must update acknowledgment evidence only and must not change tender decision state without a separate authorized tender workflow.
- Tender actions must prevent tender actions from using the wrong message type contract.
- Unsupported or mismatched message types must be rejected with a stable validation error and sanitized audit evidence.

## Parser And Validator Requirements

Each message type must pass through the correct parser and validator before workflow execution:

- 204 parser extracts customer, partner, references, lane, equipment, pickup, delivery, rate, deadline, control numbers, and tender terms.
- 990 response builder emits accept, reject, or retry response payloads from a validated tender decision.
- 214 parser or builder handles shipment status, appointment, location, timestamp, and event code data.
- 997 parser or builder handles functional acknowledgment control numbers, accepted state, accepted-with-errors state, and rejected state.
- 999 parser or builder handles implementation acknowledgment validation, accepted state, accepted-with-errors state, and rejected state.

## Audit And Evidence

Every message path must record company, partner, message type, direction, parser version, validator version, control number, source route, target workflow, result, actor or service identity, correlation id, and redacted payload reference.

Message ownership must be documented in `apiroutes.md` or integration documentation whenever a new EDI route, partner profile, parser, validator, workflow, or audit path is added.
