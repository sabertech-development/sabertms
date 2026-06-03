create table if not exists customer_document_requirements (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    required_document_types text[] not null default '{}',
    custom_document_requirements text[] not null default '{}',
    closeout_blocking boolean not null default false,
    documents_integration_enabled boolean not null default true,
    loads_closeout_integration_enabled boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists idx_customer_document_requirements_closeout
    on customer_document_requirements (company_name, loads_closeout_integration_enabled, closeout_blocking);
