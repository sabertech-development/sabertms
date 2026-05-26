create table if not exists task_recurrences (
    id uuid primary key,
    company_name text not null,
    name text not null,
    active boolean not null default true,
    frequency text not null,
    interval_count integer not null default 1,
    custom_interval_minutes integer,
    template_id uuid references task_templates(id),
    title_pattern text not null,
    task_type text not null,
    default_priority text not null default 'normal',
    default_queue text not null default 'unassigned',
    due_offset_minutes integer,
    next_run_at timestamptz not null,
    last_run_at timestamptz,
    paused_at timestamptz,
    ends_at timestamptz,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint task_recurrences_frequency_check
        check (frequency in ('daily', 'weekly', 'monthly', 'custom')),
    constraint task_recurrences_interval_check
        check (interval_count between 1 and 365),
    constraint task_recurrences_custom_interval_check
        check (custom_interval_minutes is null or custom_interval_minutes between 15 and 525600)
);

create table if not exists task_recurrence_generations (
    id uuid primary key,
    company_name text not null,
    recurrence_id uuid not null references task_recurrences(id),
    generation_key text not null,
    task_id uuid not null references tasks(id),
    generated_at timestamptz not null default now(),
    unique (company_name, recurrence_id, generation_key)
);

create index if not exists task_recurrences_company_due_idx
    on task_recurrences(company_name, active, next_run_at asc, id)
    where active = true and paused_at is null;

create index if not exists task_recurrences_company_template_idx
    on task_recurrences(company_name, template_id, updated_at desc, id);

create unique index if not exists task_recurrence_generations_unique_idx
    on task_recurrence_generations(company_name, recurrence_id, generation_key);

create index if not exists task_recurrence_generations_task_idx
    on task_recurrence_generations(company_name, task_id);
