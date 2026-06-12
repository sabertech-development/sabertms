create table if not exists operations_command_center_handoff_retries (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    retry_state text not null,
    retry_eligible boolean not null default false,
    skipped_reason text,
    blocked_reason text,
    reason text not null,
    retry_requested_by text not null,
    retry_requested_by_id uuid not null,
    retry_locked_until timestamptz,
    retry_attempt_count integer not null default 1,
    audit_operation text not null,
    correlation_id text,
    requested_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id)
);

create index if not exists operations_command_center_handoff_retries_company_state_idx
    on operations_command_center_handoff_retries (company_name, retry_state, retry_locked_until);

create index if not exists operations_command_center_handoff_retries_company_actor_idx
    on operations_command_center_handoff_retries (company_name, retry_requested_by_id, requested_at desc);
