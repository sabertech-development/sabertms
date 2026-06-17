-- LTL provider credentials, dispatch, retry, tracking, status, and ingestion storage.
-- Rollback: export tenant-scoped provider account rows, provider operation rows,
-- inbound provider event rows, linked tender/tracking/document side effects, and
-- audit references before dropping additive tables or rolling forward with a
-- compatible application revision.
-- Risk: additive provider-governance storage only; no STLoads, load board, or
-- non-LTL order data is rewritten.

create table if not exists ltl_provider_accounts (
    id uuid primary key,
    company_name text not null,
    order_id uuid references ltl_orders(id) on delete cascade,
    provider_key text not null,
    provider_name text not null,
    account_reference text not null,
    credential_secret_ref text,
    credential_state text not null default 'missing',
    capability_state text not null default 'unknown',
    health_state text not null default 'unknown',
    outage_state text not null default 'clear',
    maintenance_window_start timestamptz,
    maintenance_window_end timestamptz,
    capabilities jsonb not null default '{}'::jsonb,
    account_mapping jsonb not null default '{}'::jsonb,
    credential_fingerprint text,
    created_by text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_provider_accounts_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_provider_accounts_provider_not_blank check (length(trim(provider_key)) > 0),
    constraint ltl_provider_accounts_name_not_blank check (length(trim(provider_name)) > 0),
    constraint ltl_provider_accounts_reference_not_blank check (length(trim(account_reference)) > 0),
    constraint ltl_provider_accounts_credential_state_check check (
        credential_state in ('missing', 'valid', 'invalid', 'expired', 'revoked', 'rotation_required')
    ),
    constraint ltl_provider_accounts_capability_state_check check (
        capability_state in ('unknown', 'enabled', 'disabled', 'partial')
    ),
    constraint ltl_provider_accounts_health_state_check check (
        health_state in ('unknown', 'healthy', 'degraded', 'outage', 'maintenance', 'disabled')
    ),
    constraint ltl_provider_accounts_outage_state_check check (
        outage_state in ('clear', 'active', 'resolved', 'monitoring')
    ),
    constraint ltl_provider_accounts_maintenance_window_check check (
        maintenance_window_start is null
        or maintenance_window_end is null
        or maintenance_window_end >= maintenance_window_start
    )
);

create unique index if not exists ltl_provider_accounts_company_order_provider_uidx
    on ltl_provider_accounts(company_name, order_id, provider_key)
    where order_id is not null;

create unique index if not exists ltl_provider_accounts_company_provider_uidx
    on ltl_provider_accounts(company_name, provider_key)
    where order_id is null;

create index if not exists ltl_provider_accounts_company_health_idx
    on ltl_provider_accounts(company_name, health_state, outage_state, updated_at desc);

create table if not exists ltl_provider_operations (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    provider_key text not null,
    operation_family text not null,
    operation_type text not null,
    operation_state text not null default 'queued',
    provider_correlation_id text,
    provider_request_id text,
    provider_response_state text,
    retry_parent_operation_id uuid references ltl_provider_operations(id) on delete set null,
    attempt_number integer not null default 1,
    failure_class text,
    payload_hash text,
    sanitized_payload jsonb not null default '{}'::jsonb,
    response_summary jsonb not null default '{}'::jsonb,
    duplicate_key text,
    timeout_at timestamptz,
    next_retry_at timestamptz,
    dead_letter_reason text,
    manual_recovery_reason text,
    actor_email text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_provider_operations_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_provider_operations_provider_not_blank check (length(trim(provider_key)) > 0),
    constraint ltl_provider_operations_family_check check (
        operation_family in ('credential', 'capability', 'health', 'tender_dispatch', 'retry', 'tracking', 'status', 'document', 'webhook', 'incident')
    ),
    constraint ltl_provider_operations_state_check check (
        operation_state in ('queued', 'sent', 'accepted', 'rejected', 'failed', 'retryable', 'dead_letter', 'manual_recovery', 'canceled', 'timeout', 'reconciled', 'ingested', 'quarantined', 'duplicate', 'skipped')
    ),
    constraint ltl_provider_operations_failure_class_check check (
        failure_class is null or failure_class in ('retryable', 'non_retryable', 'credential_failure', 'validation_failure', 'provider_outage', 'duplicate', 'stale_order', 'tenant_mismatch', 'manual_recovery_required')
    ),
    constraint ltl_provider_operations_attempt_positive check (attempt_number > 0)
);

create index if not exists ltl_provider_operations_company_order_idx
    on ltl_provider_operations(company_name, order_id, operation_family, operation_state, created_at desc);

create unique index if not exists ltl_provider_operations_duplicate_key_uidx
    on ltl_provider_operations(company_name, order_id, duplicate_key)
    where duplicate_key is not null;

create table if not exists ltl_provider_inbound_events (
    id uuid primary key,
    company_name text not null,
    order_id uuid references ltl_orders(id) on delete cascade,
    provider_key text not null,
    provider_event_id text not null,
    event_type text not null,
    event_at timestamptz not null default now(),
    signature_state text not null default 'verified',
    normalized_state text not null default 'received',
    payload_hash text,
    sanitized_payload jsonb not null default '{}'::jsonb,
    quarantine_reason text,
    created_at timestamptz not null default now(),
    constraint ltl_provider_inbound_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_provider_inbound_provider_not_blank check (length(trim(provider_key)) > 0),
    constraint ltl_provider_inbound_event_id_not_blank check (length(trim(provider_event_id)) > 0),
    constraint ltl_provider_inbound_signature_check check (
        signature_state in ('verified', 'missing', 'invalid', 'not_required')
    ),
    constraint ltl_provider_inbound_normalized_state_check check (
        normalized_state in ('received', 'normalized', 'duplicate', 'stale', 'quarantined', 'rejected')
    )
);

create unique index if not exists ltl_provider_inbound_event_uidx
    on ltl_provider_inbound_events(company_name, provider_key, provider_event_id);

create index if not exists ltl_provider_inbound_company_order_idx
    on ltl_provider_inbound_events(company_name, order_id, event_at desc, created_at desc)
    where order_id is not null;
