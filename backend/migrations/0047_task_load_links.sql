create table if not exists task_load_links (
    id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id),
    task_id uuid not null references tasks(id),
    load_event_id uuid references load_events(id),
    issue_kind text not null,
    blocks_closeout boolean not null default false,
    created_by_user_id uuid references users(id),
    resolved_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, load_id, task_id)
);

create index if not exists task_load_links_company_load_idx
    on task_load_links(company_name, load_id, resolved_at, created_at desc, id);

create index if not exists task_load_links_company_task_idx
    on task_load_links(company_name, task_id, updated_at desc, id);

create index if not exists task_load_links_open_blockers_idx
    on task_load_links(company_name, load_id, blocks_closeout, resolved_at)
    where blocks_closeout = true and resolved_at is null;
