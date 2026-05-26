create table if not exists task_attachments (
    id uuid primary key,
    company_name text not null,
    task_id uuid not null references tasks(id),
    file_name text not null,
    content_type text not null,
    size_bytes bigint not null,
    storage_key text not null,
    virus_scan_status text not null,
    uploaded_by_user_id uuid references users(id),
    removed_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    removed_at timestamptz
);

create index if not exists task_attachments_company_task_idx
    on task_attachments (company_name, task_id, created_at desc);

create index if not exists task_attachments_company_active_idx
    on task_attachments (company_name, task_id, id)
    where removed_at is null;
