create table if not exists operations_command_center_snoozes (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    snooze_state text not null,
    snoozed_by text not null,
    snoozed_by_id uuid not null,
    reason text not null,
    snoozed_until timestamptz not null,
    active boolean not null default true,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id)
);

create index if not exists operations_command_center_snoozes_company_until_idx
    on operations_command_center_snoozes (company_name, active, snoozed_until);

create index if not exists operations_command_center_snoozes_company_state_idx
    on operations_command_center_snoozes (company_name, snooze_state, active);
