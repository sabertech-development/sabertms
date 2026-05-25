# Loads Legal Hold

Legal hold and litigation hold preserve the complete load record family.

Routes:

- `GET /api/loadboard/loads/:id/legal-hold`
- `PUT /api/loadboard/loads/:id/legal-hold`

Request:

```json
{
  "legal_hold": true,
  "litigation_hold": true,
  "reason": "Claim litigation",
  "expected_updated_at": "optional-load-updated-at"
}
```

Behavior:

- Hold state is stored as `legal_hold_updated` events in `load_events`.
- The latest hold event is the current hold state.
- The hold applies to loads, load events, documents, notes, exports, and search audit rows.
- Document and attachment removal routes return `load_under_legal_hold` while either legal hold or litigation hold is active.
- Export and audit rows remain retained; cleanup jobs must skip held loads.
- Releasing a hold only makes the load eligible for normal retention review. It does not delete data.

Access:

- Both routes require authentication and company scope.
- Both routes require `loads.admin` or compatible admin permission.
- `PUT` requires `x-sabertms-csrf: loads.v1`.
- Every hold change writes an audited load event with reason, actor, company, route correlation id, and hold state.
