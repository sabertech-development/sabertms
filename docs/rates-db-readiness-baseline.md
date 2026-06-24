# Rates Database Readiness Baseline

## Durable Tables

- finance_rates
- finance_rate_versions
- finance_rate_formulas
- finance_rate_books
- finance_rate_saved_views
- finance_rate_import_batches
- finance_rate_exports
- finance_rate_approvals
- finance_rate_documents
- finance_rate_usage_snapshots
- finance_rate_conflicts
- finance_rate_notifications
- finance_rate_legal_holds
- finance_rate_events
- finance_rate_outbox
- finance_rate_audit
- finance_rate_idempotency_keys
- finance_rate_kill_switches
- finance_rate_consumer_registry
- finance_rate_visibility_policies
- finance_rate_diagnostics

## Index Families

- tenant index
- customer index
- carrier index
- lane index
- location hierarchy index
- effective dates index
- approval state index
- conflict state index
- import batch index
- usage index
- active lookup index
- rate book index
- legal hold index
- event state index
- formula version index

## Role Grants

- finance_rates_read
- finance_rates_write
- finance_rates_approve
- finance_rates_margin
- finance_rates_export
- finance_rates_import
- finance_rates_bulk
- finance_rates_support
- finance_rates_legal_hold
- finance_rates_kill_switch
- finance_rates_event_replay

## Gate

The readiness gate is SELECT-only. Missing tables, index families, or role grants fail the production freeze gate.
