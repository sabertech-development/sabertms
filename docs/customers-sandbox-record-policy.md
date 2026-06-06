# Customer Sandbox Record Policy

Customer records can be marked with `sandbox_record`, `sandbox_reason`, `sandbox_created_by_user_id`, and `sandbox_created_at` when they are sandbox records or test customer records. The marker is tenant-scoped on the customer row so downstream production workflows can make the same decision from one source of truth.

The default production views exclude sandbox records with `customer_default_excludes_sandbox_records`. Operators can still locate a sandbox or test customer from explicit non-default views and the customer detail page shows a sandbox badge with the reason.

Sandbox records are blocked from production loads, exports, invoices, tenders, and customer notifications through `customer_prevent_sandbox_production_load`, `customer_prevent_sandbox_export`, `customer_prevent_sandbox_invoice`, `customer_prevent_sandbox_tender`, and `customer_prevent_sandbox_notification`. The API returns `customer_sandbox_record_blocked` when a sandbox record reaches a production-only workflow.

The customer create and update paths audit sandbox record creation and use with the `customer_sandbox_record_policy_update` operation and `customer_sandbox_record_policy` record type. Audit payloads include the sandbox reason, policy controls, changed fields, idempotency key, correlation id, actor, and company.
