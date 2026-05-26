create table if not exists task_templates (
    id uuid primary key,
    company_name text not null,
    name text not null,
    active boolean not null default true,
    title_pattern text not null,
    task_type text not null,
    default_priority text not null default 'normal',
    default_queue text not null default 'unassigned',
    due_offset_minutes integer,
    required_related_entity_type text,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_templates_due_offset_bounds
        check (due_offset_minutes is null or due_offset_minutes between -43200 and 43200)
);

create index if not exists task_templates_company_active_idx
    on task_templates(company_name, active, updated_at desc, id);

create index if not exists task_templates_company_type_idx
    on task_templates(company_name, task_type, updated_at desc, id)
    where active = true;

create index if not exists task_templates_company_related_idx
    on task_templates(company_name, required_related_entity_type, updated_at desc, id)
    where active = true;
