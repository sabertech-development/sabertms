create table if not exists task_document_links (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id),
    task_id uuid not null references tasks(id),
    issue_kind text not null,
    document_status text not null,
    created_by_user_id uuid references users(id),
    resolved_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, document_id, task_id)
);

create index if not exists task_document_links_company_document_idx
    on task_document_links(company_name, document_id, resolved_at, created_at desc, id);

create index if not exists task_document_links_company_task_idx
    on task_document_links(company_name, task_id, updated_at desc, id);
