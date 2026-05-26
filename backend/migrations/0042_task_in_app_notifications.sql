create table if not exists task_notifications (
    id uuid primary key,
    company_name text not null,
    recipient_user_id uuid not null references users(id),
    task_id uuid not null references tasks(id),
    kind text not null,
    title text not null,
    body text,
    route_target text not null,
    dedupe_key text not null,
    is_read boolean not null default false,
    read_at timestamptz,
    created_at timestamptz not null default now(),
    unique (company_name, task_id, recipient_user_id, kind, dedupe_key)
);

create index if not exists task_notifications_recipient_unread_idx
    on task_notifications (company_name, recipient_user_id, is_read, created_at desc);

create index if not exists task_notifications_task_idx
    on task_notifications (company_name, task_id, created_at desc);
