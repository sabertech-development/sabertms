create table if not exists customer_data_retention_policies (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    retention_rules jsonb not null default '{}'::jsonb,
    legal_hold_override boolean not null default false,
    purge_policy jsonb not null default '{}'::jsonb,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_data_retention_policies_rules_object_check
        check (jsonb_typeof(retention_rules) = 'object'),
    constraint customer_data_retention_policies_purge_object_check
        check (jsonb_typeof(purge_policy) = 'object')
);

create unique index if not exists customer_data_retention_policies_company_customer_uq
    on customer_data_retention_policies (company_name, customer_id);

create index if not exists customer_data_retention_policies_customer_idx
    on customer_data_retention_policies (customer_id);

create index if not exists customer_data_retention_policies_legal_hold_idx
    on customer_data_retention_policies (company_name, legal_hold_override)
    where legal_hold_override;

create index if not exists customer_data_retention_policies_updated_idx
    on customer_data_retention_policies (company_name, updated_at desc);
