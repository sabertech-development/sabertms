create table if not exists task_tracking_links (
    id uuid primary key,
    company_name text not null,
    tracking_event_id uuid not null references load_events(id),
    load_id uuid not null references loads(id),
    task_id uuid not null references tasks(id),
    issue_kind text not null,
    tracking_state text not null,
    created_by_user_id uuid references users(id),
    resolved_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists task_tracking_links_company_event_idx
    on task_tracking_links(company_name, tracking_event_id, resolved_at, created_at desc, id);

create index if not exists task_tracking_links_company_task_idx
    on task_tracking_links(company_name, task_id, updated_at desc, id);

create unique index if not exists task_tracking_links_active_dedupe_idx
    on task_tracking_links(company_name, tracking_event_id, issue_kind)
    where resolved_at is null;
