create table if not exists operations_command_center_exception_handoffs (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    from_owner text not null,
    to_owner text not null,
    reason text not null,
    due_time timestamptz not null,
    current_blocker_state text not null,
    next_action text not null,
    handoff_state text not null default 'pending',
    decision_reason text,
    decided_by text,
    decided_by_id uuid,
    decided_at timestamptz,
    duplicate_key text not null,
    active boolean not null default true,
    created_by text not null,
    created_by_id uuid not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists operations_command_center_exception_handoffs_active_duplicate_idx
    on operations_command_center_exception_handoffs (company_name, duplicate_key)
    where active and handoff_state = 'pending';

create index if not exists operations_command_center_exception_handoffs_company_item_idx
    on operations_command_center_exception_handoffs (company_name, item_id, created_at desc);

create index if not exists operations_command_center_exception_handoffs_company_state_idx
    on operations_command_center_exception_handoffs (company_name, handoff_state, due_time);

create index if not exists operations_command_center_exception_handoffs_company_owner_idx
    on operations_command_center_exception_handoffs (company_name, to_owner, handoff_state);
