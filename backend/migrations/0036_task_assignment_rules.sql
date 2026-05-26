create table if not exists task_assignment_rules (
    id uuid primary key,
    company_name text not null,
    name text not null,
    priority integer not null default 100,
    active boolean not null default true,
    match_task_type text,
    match_source text,
    match_customer text,
    match_lane text,
    match_related_entity_type text,
    match_related_entity_id uuid,
    default_queue text not null default 'unassigned',
    default_assigned_user_id uuid references users(id),
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists task_assignment_rules_company_priority_idx
    on task_assignment_rules(company_name, priority, updated_at desc, id)
    where active = true;

create index if not exists task_assignment_rules_company_active_idx
    on task_assignment_rules(company_name, active, updated_at desc, id);

create index if not exists task_assignment_rules_company_type_idx
    on task_assignment_rules(company_name, match_task_type, priority, id)
    where active = true;

create index if not exists task_assignment_rules_company_related_idx
    on task_assignment_rules(company_name, match_related_entity_type, match_related_entity_id, priority, id)
    where active = true;
