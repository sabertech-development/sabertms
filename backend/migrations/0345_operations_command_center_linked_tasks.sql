create table if not exists operations_command_center_linked_tasks (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    task_id text not null,
    task_route text not null,
    task_state text not null default 'open',
    task_owner text not null,
    due_time timestamptz,
    severity text not null,
    next_action text not null,
    reason text not null,
    duplicate_key text not null,
    active boolean not null default true,
    created_by text not null,
    created_by_id uuid not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists operations_command_center_linked_tasks_active_duplicate_idx
    on operations_command_center_linked_tasks (company_name, duplicate_key)
    where active and task_state in ('open', 'pending', 'blocked');

create index if not exists operations_command_center_linked_tasks_company_item_idx
    on operations_command_center_linked_tasks (company_name, item_id, created_at desc);

create index if not exists operations_command_center_linked_tasks_company_source_idx
    on operations_command_center_linked_tasks (company_name, module, record_id);

create index if not exists operations_command_center_linked_tasks_company_task_idx
    on operations_command_center_linked_tasks (company_name, task_id);

create index if not exists operations_command_center_linked_tasks_company_actor_idx
    on operations_command_center_linked_tasks (company_name, created_by_id, created_at desc);
