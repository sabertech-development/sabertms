# Finance Accounting Observability Decision

Status: contract_metadata_sufficient_for_freeze

Decision:
- No new Accounting observability browser route is added.
- No new Accounting diagnostics API route is added.
- Existing route-backed contract metadata, stable errors, audit evidence, and targeted source checks are sufficient for this freeze pass.
- Real metrics plumbing remains a follow-up for a separately approved observability batch.

Covered signals:
- list/detail health
- slow queries
- failed exports
- failed lifecycle mutations
- permission denials
- redaction decisions
- stale-version conflicts
- idempotency conflicts
- audit write failures
- dispute spikes
- overdue aging drift
- reconciliation failures

Support-safety:
- Any future diagnostic surface must require `finance.accounting.support`.
- Support details must remain collapsed and support-safe.
- Diagnostics must redact SQL, stack traces, database URLs, credentials, tokens, bank references, tax identifiers, restricted financial values, raw request bodies, raw response bodies, and cross-company data.

Route impact:
- No browser route added.
- No API route added.
- No middleware route added.
