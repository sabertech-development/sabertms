# EDI Tender Smoke Tests

EDI tender smoke tests verify the minimum production path for `/edi` and the EDI tender route family before release. Run these checks locally and after deployment with approved company-scoped test records only. No demo tenders, placeholder payloads, fake partner records, or browser-invented rows may be used as evidence.

STLoads remains the loadboard of record. These smoke tests verify Saber TMS EDI tender workflow routes only and must not publish, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records.

## Authenticated UI Smoke

1. Sign in as an authenticated user with EDI tender read permission.
2. Open `/edi`.
3. Verify `GET /api/auth/session` succeeds and the company name, permission-gated controls, saved views, filters, command bar, table, and inspector shell render.
4. Verify the page uses `GET /api/loadboard/loads/tenders` and shows company scoped, partner scoped data only.
5. Verify empty state and filtered-empty state show no placeholder rows when the route returns no tenders.

## Route Smoke

| Check | Route | Expected Result |
| --- | --- | --- |
| List | `GET /api/loadboard/loads/tenders` | Authenticated response is company scoped and partner scoped. |
| Export | `GET /api/loadboard/loads/tenders/export` | Permitted user receives CSV with redacted allowlist fields and audit evidence. |
| Accept | `POST /api/loadboard/loads/tenders/:tender_id/accept` | Permitted user can submit with `x-sabertms-csrf: loads.v1`, `idempotency-key`, and `expected_updated_at`; response is audited. |
| Reject | `POST /api/loadboard/loads/tenders/:tender_id/reject` | Permitted user can submit a safe reason with CSRF, idempotency, and expected timestamp; response is audited. |
| Hold | `POST /api/loadboard/loads/tenders/:tender_id/hold` | Permitted user can submit hold reason and owner with CSRF, idempotency, and expected timestamp; response is audited. |
| Retry | `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | Permitted user can retry failed response delivery with CSRF, idempotency, and expected timestamp; response is audited. |

## Unauthenticated Smoke

Unauthenticated requests to `/edi`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` must be rejected through the configured sign-in redirect or an HTTP unauthorized response. They must not return tender payload, company scoped data, partner scoped data, raw payload, CSV export, stack traces, or mutation results.

## Required Evidence

Record route, user role, company, partner scope, response status, result count where applicable, mutation idempotency key, correlation id, audit event name, and whether the result was local or deployed. Failed smoke checks block release until resolved.

Expected focused test command:

```powershell
cargo test -p broker-backend --bin broker-backend edi_tender_smoke_tests_cover_authenticated_ui_routes_and_denials
```
