create table if not exists document_links (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    linked_record_type text not null,
    linked_record_id uuid not null,
    linked_by_user_id uuid references users(id) on delete set null,
    reason text,
    created_at timestamptz not null default now(),
    removed_at timestamptz,
    removed_by_user_id uuid references users(id) on delete set null,
    remove_reason text,
    updated_at timestamptz not null default now(),
    constraint document_links_record_type_check check (
        linked_record_type in ('load', 'task', 'invoice', 'claim', 'tracking_event')
    )
);

create unique index if not exists document_links_active_unique_idx
    on document_links(company_name, document_id, linked_record_type, linked_record_id)
    where removed_at is null;

create index if not exists document_links_company_document_idx
    on document_links(company_name, document_id, removed_at, created_at desc, id);

create index if not exists document_links_company_record_idx
    on document_links(company_name, linked_record_type, linked_record_id, removed_at, created_at desc, id);
