# Finance Reporting Metric Dictionary

This dictionary defines the authoritative source contract for `/reporting` finance report snapshots. Report execution is company scoped, uses local Saber source tables only, and records `source_lineage`, `as_of_timestamp`, `timezone`, `currency_code`, and reconciliation fields on every run snapshot.

## Shared Rules

- Company scope: every source query filters `company_name = session.company_name`.
- Date bounds: every source query applies the documented date field between `date_from` and `date_to`.
- Timezone: report snapshots declare `timezone: UTC`.
- Currency: monetary values are returned as decimal strings with `currency_code: USD` until multi-currency settlement is implemented.
- Rounding: database decimal values are summed as decimals and serialized as strings. No integer row-count multiplier or placeholder amount is allowed.
- Redaction: restricted reports require `finance.reporting.restricted`; otherwise `revenue_amount`, `cost_amount`, `margin_amount`, `margin_percent`, `fuel_amount`, and `ifta_tax_due` are null in JSON and `[redacted]` in exports.
- Reconciliation: snapshots include `input_row_count`, `included_row_count`, `excluded_row_count`, and `exclusion_reasons`.
- Lineage: each source entry records table, date field, company scope field, join keys, and source row count.

## Source Tables

| Source | Date field | Company scope | Join keys | Metrics |
| --- | --- | --- | --- | --- |
| `loads` | `created_at` | `company_name` | `loads.id` | `load_count`, input load population |
| `documents` | `created_at` | `company_name` | `documents.entity_id -> loads.id` when `entity_type = load` | `document_count` |
| `finance_accounting_invoices` | `created_at` | `company_name` | `load_id`, `load_number` | `invoice_count`, `billing_ready_invoice_count`, `billing_hold_invoice_count`, `revenue_amount`, `accessorial_amount` |
| `finance_carrier_payments` | `created_at` | `company_name` | `load_id`, `load_number`, `run_id` | `carrier_payment_count`, `carrier_cost_amount`, `carrier_deduction_amount` |
| `finance_fuel_transactions` | `transaction_date`, fallback `created_at` | `company_name` | `load_id`, `load_number` where populated | `fuel_transaction_count`, `fuel_amount`, `fuel_gallons` |
| `finance_ifta_periods` | `date_start`, fallback `created_at` | `company_name` | `fuel_purchase_ids`, `unit_ids`, `trip_evidence_refs` | `ifta_period_count`, `ifta_tax_due`, `ifta_miles`, `ifta_gallons` |
| `search_audit_log` | `created_at` | `company_name` | `record_id` | `audit_event_count` |

## Report Keys

| Report key | Revenue source | Cost source | Input rows | Included rows | Exclusion reason |
| --- | --- | --- | --- | --- | --- |
| `load_revenue` | `finance_accounting_invoices.invoice_amount + accessorial_amount` | none | loads + accounting invoices | accounting invoices | `loads_without_accounting_invoice` |
| `carrier_cost` | none | `finance_carrier_payments.payment_amount - deduction_amount` | loads + carrier payments | carrier payments | `loads_without_carrier_payment` |
| `margin_summary` | accounting invoice and accessorial totals | carrier payment totals net of deductions, plus available fuel/IFTA evidence in lineage | loads + invoices + carrier payments + fuel transactions + IFTA periods | invoices + carrier payments + fuel transactions + IFTA periods | `loads_without_finance_evidence` |
| `fuel_ifta` | none | `finance_fuel_transactions.total_amount + finance_ifta_periods.tax_due` | fuel transactions + IFTA periods | fuel transactions + IFTA periods | none |
| `document_billing` | accounting invoice and accessorial totals | none | documents + accounting invoices | documents + accounting invoices | none |
| `audit_activity` | none | none | search audit events | search audit events | none |

## Snapshot Fields

Each run snapshot row includes the report label, source counts, finance metrics, `currency_code`, `input_row_count`, `included_row_count`, `excluded_row_count`, `exclusion_reasons`, and `redaction_state`. The snapshot root includes `generated_from`, `source_lineage`, `as_of_timestamp`, `timezone`, `currency_code`, `date_from`, `date_to`, `filters`, `reconciliation`, and `rows`.
