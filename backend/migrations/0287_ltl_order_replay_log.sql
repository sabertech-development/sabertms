-- LTL order disaster recovery replay log.
-- Rollback: export replay and audit evidence before dropping ltl_order_replay_log.
-- Risk: additive schema only; no replay side effects run during migration.

create table if not exists ltl_order_replay_log (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    operation text not null,
    provider_reference text,
    failed_correlation_id text,
    replay_correlation_id text not null,
    duplicate_key text not null,
    result_state text not null,
    dry_run boolean not null default false,
    partial_failure_recovery boolean not null default false,
    reason text not null,
    requester text,
    approval_id text,
    processed_count integer not null default 0,
    applied_count integer not null default 0,
    skipped_count integer not null default 0,
    failed_count integer not null default 0,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_replay_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_replay_operation_not_blank check (length(trim(operation)) > 0),
    constraint ltl_replay_reason_not_blank check (length(trim(reason)) > 0),
    constraint ltl_replay_reference_present check (
        provider_reference is not null or failed_correlation_id is not null
    ),
    constraint ltl_replay_counts_non_negative check (
        processed_count >= 0 and applied_count >= 0 and skipped_count >= 0 and failed_count >= 0
    ),
    constraint ltl_replay_result_state_check check (
        result_state in ('dry_run', 'queued', 'completed', 'partial', 'failed', 'duplicate_prevented')
    ),
    constraint ltl_replay_operation_check check (
        operation in (
            'tender',
            'provider_callback',
            'tracking_update',
            'document_generation',
            'billing_handoff',
            'edi_acknowledgement',
            'export',
            'notification',
            'audit_write'
        )
    )
);

create unique index if not exists ltl_replay_company_order_duplicate_uidx
    on ltl_order_replay_log(company_name, order_id, duplicate_key);

create index if not exists ltl_replay_company_order_created_idx
    on ltl_order_replay_log(company_name, order_id, created_at desc);

create index if not exists ltl_replay_company_operation_state_idx
    on ltl_order_replay_log(company_name, operation, result_state, created_at desc);

create index if not exists ltl_replay_company_provider_reference_idx
    on ltl_order_replay_log(company_name, provider_reference)
    where provider_reference is not null;

create index if not exists ltl_replay_company_failed_correlation_idx
    on ltl_order_replay_log(company_name, failed_correlation_id)
    where failed_correlation_id is not null;
