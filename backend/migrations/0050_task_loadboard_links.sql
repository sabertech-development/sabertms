create table if not exists task_loadboard_links (
    id uuid primary key,
    company_name text not null,
    loadboard_event_id uuid not null references load_events(id),
    load_id uuid not null references loads(id),
    task_id uuid not null references tasks(id),
    issue_kind text not null,
    remote_record_id text,
    retry_action text,
    retry_requested_at timestamptz,
    retry_requested_by_user_id uuid references users(id),
    resolved_at timestamptz,
    created_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, loadboard_event_id, task_id)
);

create index if not exists task_loadboard_links_company_event_idx
    on task_loadboard_links(company_name, loadboard_event_id, resolved_at, created_at desc);

create index if not exists task_loadboard_links_company_task_idx
    on task_loadboard_links(company_name, task_id);

create index if not exists task_loadboard_links_retry_idx
    on task_loadboard_links(company_name, retry_requested_at desc, loadboard_event_id)
    where retry_requested_at is not null;
