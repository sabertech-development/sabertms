# EDI Tender Visual Contract

EDI tender visual contract keeps `/edi` aligned with the production Saber operational UI. The surface must stay dense, scannable, route-backed, and free of demo rows.

STLoads remains the loadboard of record. Visual cleanup adds no STLoads publish, withdraw, close, requeue, book, or mutation behavior.

## Surfaces

Clean tabs, buttons, tables, filters, inspector, empty states, diagnostics, detail sections, and action bars. Remove raw API labels, weak outlines, giant empty panels, clipped columns, overlapping labels, inconsistent buttons, HTML-looking links, stack traces, enum labels, and debug text.

## States

Visual checks cover desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, empty, permission-denied, degraded, and no raw API text states. Buttons must use stable labels and disabled guard text; tables must preserve column widths; inspector content must scroll without overlapping the table.

## Route Coverage

- `/edi`
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/bulk`
- `GET /api/loadboard/loads/tenders/export`

