create table if not exists document_versions (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    version_number integer not null,
    file_name text not null,
    document_type text not null,
    status text not null,
    content_type text not null,
    file_size_bytes bigint not null,
    source text not null,
    reason text,
    created_by_user_id uuid references users(id) on delete set null,
    created_by_email text not null,
    created_at timestamptz not null default now(),
    is_current boolean not null default false,
    constraint document_versions_version_number_check check (version_number > 0),
    constraint document_versions_file_size_check check (file_size_bytes > 0)
);

create unique index if not exists document_versions_document_version_idx
    on document_versions(company_name, document_id, version_number);

create unique index if not exists document_versions_current_idx
    on document_versions(company_name, document_id)
    where is_current;

create index if not exists document_versions_document_created_idx
    on document_versions(company_name, document_id, created_at desc, version_number desc);
