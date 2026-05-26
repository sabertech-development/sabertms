create table if not exists task_accounting_links (
    id uuid primary key,
    company_name text not null,
    record_kind text not null,
    record_id text not null,
    invoice_id uuid references invoices(id),
    settlement_ref text,
    task_id uuid not null references tasks(id),
    issue_kind text not null,
    restricted_fields jsonb not null default '{}'::jsonb,
    created_by_user_id uuid references users(id),
    completed_by_user_id uuid references users(id),
    completed_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, record_kind, record_id, task_id)
);

create index if not exists task_accounting_links_company_record_idx
    on task_accounting_links(company_name, record_kind, record_id, completed_at, created_at desc, id);

create index if not exists task_accounting_links_company_task_idx
    on task_accounting_links(company_name, task_id, updated_at desc, id);
