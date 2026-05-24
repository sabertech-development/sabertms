# Loads Retention Policy

## Scope

Loads retention policy applies to load records, load events, exports, audit rows, documents, and tracking data used by the Saber TMS Loads workflow.

This policy aligns cleanup with company and regulatory requirements. A legal hold, customer hold, tax hold, billing hold, insurance hold, security hold, or regulatory retention hold overrides the standard cleanup windows. Held data must not be deleted or anonymized until the hold is released and audited.

## Retention Classes

Load records:

- Data: `loads` rows and company-scoped load identity, status, customer, origin, destination, assignment, lifecycle, and update timestamps.
- Retention: 7 years after load close or cancellation.
- Reason: freight movement history, customer support, billing support, carrier disputes, claims, insurance review, and tax review.
- Affected routes: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, and `POST /api/loadboard/loads/bulk`.

Load events:

- Data: `load_events` rows for status changes, assignment changes, STLoads handoffs, document readiness, tracking updates, accounting events, and operator actions.
- Retention: 7 years when tied to load lifecycle, billing, carrier settlement, STLoads handoff, or customer communication state.
- Reason: auditability, operational history, claims support, billing support, and dispute review.
- Affected routes: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `POST /api/loadboard/stloads/push`, and future `GET /api/loadboard/loads/:id/events`.

Exports:

- Data: export audit rows in `search_audit_log`; CSV files are streamed and are not stored by Saber TMS.
- Retention: 24 months for export audit metadata.
- Reason: export permission review, data-access traceability, and security review.
- Affected route: `GET /api/loadboard/loads/export`.

Audit rows:

- Data: Loads-scoped `search_audit_log` rows and load-local audit metadata stored in `load_events`.
- Retention: 7 years for mutation audit rows and 24 months for export-only audit rows.
- Reason: route accountability, operator action review, compliance support, and incident response.
- Affected routes: `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, `GET /api/loadboard/loads/export`, and `POST /api/loadboard/stloads/push`.

Documents:

- Data: `documents` rows with `entity_type = 'load'`, document metadata, document readiness state, and storage references.
- Retention: 7 years after load close or cancellation for BOL, POD, rate confirmation, invoice, tender, claim, settlement, and compliance documents.
- Reason: billing, proof of delivery, customer disputes, carrier settlement, claims, and tax review.
- Affected routes: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, document browser routes, and future load document APIs.

Tracking data:

- Data: tracking data in `load_events`, carrier check calls, location updates, ETA updates, stale tracking indicators, provider state, and route progress metadata.
- Retention: 36 months after load close or cancellation unless required for claim, safety, customer, billing, insurance, or legal review.
- Reason: service-level review, customer service, exception investigation, and claim reconstruction.
- Affected routes: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, tracking browser routes, and future load tracking APIs.

## Holds

Retention holds are company-scoped and must apply to the complete load record family: `loads`, `load_events`, load-scoped `documents`, Loads-scoped `search_audit_log`, tracking data, export audit metadata, and related accounting or message references when they explain the held load.

Cleanup must skip any load under legal hold or regulatory retention hold. Hold changes must be permission-gated, audited, and reviewed before release. A hold release does not delete data immediately; it makes the load eligible for the next scheduled cleanup task if the retention window has expired.

## Cleanup Task

A scheduled cleanup task should run outside request handling. Code Engine scheduled jobs or an operations-controlled database job may execute cleanup after verifying company scope, retention window, and hold status.

Cleanup SQL must be conservative:

```sql
-- Export audit metadata after 24 months.
delete from search_audit_log
where route = 'GET /api/loadboard/loads/export'
  and created_at < now() - interval '24 months'
  and not exists (
      select 1
      from loads
      where search_audit_log.record_id = loads.id::text
        and coalesce(loads.legal_hold, false) = true
  );

-- Tracking-only events after 36 months when not held.
delete from load_events
where created_at < now() - interval '36 months'
  and (
      event_type ilike '%tracking%'
      or event_type ilike '%check_call%'
  )
  and not exists (
      select 1
      from loads
      where loads.id = load_events.load_id
        and coalesce(loads.legal_hold, false) = true
  );
```

Permanent deletion of core load records, billing evidence, documents, or lifecycle audit rows requires a separately reviewed cleanup migration or job plan. The plan must prove that the load is closed or cancelled, the retention window has expired, no legal hold exists, no regulatory retention hold exists, and no open claim, billing dispute, invoice, carrier settlement, customer dispute, insurance review, or STLoads reconciliation remains.

## Release Gate

Loads release is blocked when retention windows, cleanup task ownership, hold behavior, or route impact are undocumented.

Retention policy changes must be reviewed before deploy when they touch load records, load events, exports, audit rows, documents, tracking data, cleanup behavior, or hold behavior.
