create table if not exists customer_edi_api_profiles (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    edi_enabled boolean not null default false,
    api_enabled boolean not null default false,
    partner_identifiers text[] not null default '{}',
    contact_owner text,
    supported_documents text[] not null default '{}',
    health_state text not null default 'not_configured',
    edi_204_ready boolean not null default false,
    edi_990_ready boolean not null default false,
    edi_214_ready boolean not null default false,
    edi_210_ready boolean not null default false,
    failure_summary text,
    failure_count integer not null default 0,
    last_failure_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists idx_customer_edi_api_profiles_health
    on customer_edi_api_profiles (company_name, health_state);

create index if not exists idx_customer_edi_api_profiles_partner
    on customer_edi_api_profiles using gin (partner_identifiers);
