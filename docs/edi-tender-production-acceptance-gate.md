# Final EDI Tender Production Acceptance Gate

final EDI tender production acceptance gate is the final signoff checklist for EDI / Tenders production readiness. It adds no runtime route and cannot approve STLoads board mutations.

STLoads remains the loadboard of record. The gate approves local Saber TMS EDI tender workflow readiness only.

## Required Evidence

Production acceptance requires route documentation, permission tests, partner profiles, mapping evidence, parser negative tests, smoke coverage, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, and owner approval.

The gate blocks signoff when evidence is missing, stale, or inconsistent with implemented routes. It also blocks release when smoke evidence lacks route coverage, exports lack redaction proof, parser negative tests are stale, permission tests do not match backend route policy, visual checks show raw API labels, accessibility checks are missing, rollback evidence is incomplete, or owner approval is absent.

## Route Coverage

- `/edi`
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/loadboard/loads/tenders/bulk`
- `GET /api/loadboard/loads/tenders/export`
- `GET /api/loadboard/loads/tenders/partners/health`

## Checks

Acceptance-gate tests cover pass, failure, stale evidence, missing route documentation, and release blocker reporting.

