create table if not exists task_reassignment_fallbacks (
    id uuid primary key,
    company_name text not null,
    fallback_owner_id uuid references users(id),
    fallback_queue text not null default 'unassigned',
    supervisor_user_id uuid references users(id),
    active boolean not null default true,
    created_by_user_id uuid references users(id),
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name)
);

create index if not exists task_reassignment_fallbacks_company_active_idx
    on task_reassignment_fallbacks(company_name, active, updated_at desc);

create index if not exists tasks_assigned_open_owner_idx
    on tasks(company_name, assigned_user_id, status, updated_at, id)
    where assigned_user_id is not null
      and status not in ('completed', 'canceled', 'cancelled', 'archived', 'closed', 'done');
