create table if not exists customer_contracts (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    contract_number text,
    status text not null default 'draft',
    effective_date date,
    expiration_date date,
    owner text,
    lane_count bigint not null default 0,
    approval_state text not null default 'pending',
    document_links uuid[] not null default '{}',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_customer_contracts_customer
    on customer_contracts (company_name, customer_id, status);

create index if not exists idx_customer_contracts_expiration
    on customer_contracts (company_name, expiration_date)
    where expiration_date is not null;

create index if not exists idx_customer_contracts_documents
    on customer_contracts using gin (document_links);
