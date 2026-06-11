create table if not exists operations_command_center_escalations (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    manager_queue text not null,
    reason_code text not null,
    reason text not null,
    severity text not null,
    next_action text not null,
    due_time timestamptz not null,
    active boolean not null default true,
    actor_id uuid not null,
    actor_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id, reason_code)
);

create unique index if not exists operations_command_center_escalations_active_unique_idx
    on operations_command_center_escalations (company_name, item_id, reason_code)
    where active;

create index if not exists operations_command_center_escalations_company_queue_idx
    on operations_command_center_escalations (company_name, manager_queue, active, due_time);

create index if not exists operations_command_center_escalations_company_due_idx
    on operations_command_center_escalations (company_name, active, due_time);
