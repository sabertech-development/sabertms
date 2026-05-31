create table if not exists document_packages (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    package_name text not null,
    package_type text not null,
    package_state text not null,
    document_count integer not null,
    created_by_email text not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists document_package_items (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    package_id uuid not null references document_packages(id) on delete cascade,
    package_order integer not null,
    document_id uuid not null references documents(id) on delete restrict,
    file_name text not null,
    document_type text not null,
    document_status text not null,
    redaction_policy text not null,
    watermark_code text not null,
    created_at timestamptz not null default now(),
    unique (company_name, package_id, package_order),
    unique (company_name, package_id, document_id)
);

create index if not exists idx_document_packages_company_created
    on document_packages (company_name, created_at desc);

create index if not exists idx_document_package_items_company_document
    on document_package_items (company_name, document_id, package_order);
