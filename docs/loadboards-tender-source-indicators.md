# Load Boards Tender Source Indicators

Document: `docs/loadboards-tender-source-indicators.md`

Load Boards tender source indicators define the source label shown for customer tender, EDI tender, manual load, imported load, recovered load, and STLoads-origin record rows. Backend contract `load_board_tender_source_indicators(` owns the source keys and operator labels so the browser does not infer origin from free text.

This adds no backend route. The indicators are read-model metadata on existing Load Boards and Loads route families.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `GET /api/loadboard/stloads/handoffs`

## Source Indicators

| Key | Operator label | Route family |
| --- | --- | --- |
| `customer_tender` | Customer tender | `GET /api/loadboard/loads/tenders` |
| `edi_tender` | EDI tender | `GET /api/loadboard/loads/tenders` |
| `manual_load` | Manual load | `GET /api/loadboard/loads` |
| `imported_load` | Imported load | `GET /api/loadboard/loads` |
| `recovered_load` | Recovered load | `GET /api/loadboard/loads` |
| `stloads_origin` | STLoads-origin record | `GET /api/loadboard/stloads/handoffs` |

Audit events are `loadboard_tender_source_recorded`, `loadboard_tender_source_corrected`, and `loadboard_tender_source_missing`.

Missing or unknown source indicators must render as Needs review and must not be silently converted to Manual load. Operator labels must be plain English and must not expose raw import codes, provider payloads, SQL errors, credentials, tokens, or internal table names.

STLoads remains the load board of record. Source indicators describe local Saber TMS provenance and must not create, publish, withdraw, close, requeue, or mutate STLoads records.
