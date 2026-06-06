# Customer Record Locking

Customer record locking protects concurrent edits across customer profile, contacts, locations, billing rules, service rules, tender rules, and contracts. Mutating requests can carry `record_lock.expected_updated_at`; when the current section `updated_at` is newer, the backend returns `customer_record_lock_conflict` so the UI can warn operators before overwriting newer data.

Conflicts are preserved in `customer_record_lock_conflicts` from `backend/migrations/0248_customer_record_lock_conflicts.sql`. Each preserved row stores the customer section, `expected_updated_at`, latest timestamp, attempted version, current version, conflict code, route, and actor so operations can preserve both versions and review the conflict later.

Section-specific conflict codes are `customer_profile_record_lock_conflict`, `customer_contacts_record_lock_conflict`, `customer_locations_record_lock_conflict`, `customer_billing_rules_record_lock_conflict`, `customer_service_rules_record_lock_conflict`, `customer_tender_rules_record_lock_conflict`, and `customer_contracts_record_lock_conflict`. Forced overwrites require `record_lock.force_overwrite` and still leave normal route audit evidence.

Stable errors include `customer_record_lock_conflict`, `customer_record_lock_conflict_query_failed`, `customer_record_lock_conflict_audit_failed`, and preservation status `customer_record_lock_conflict_preserved`.
