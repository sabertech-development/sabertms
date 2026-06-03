create table if not exists customer_rate_agreements (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    contract_lanes text[] not null default '{}',
    spot_quote_history text[] not null default '{}',
    fuel_surcharge_rules text,
    accessorial_rules text,
    minimum_charges text,
    detention_rules text,
    layover_rules text,
    expiration_alert_days integer,
    rate_visibility_restricted boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists idx_customer_rate_agreements_customer
    on customer_rate_agreements (company_name, customer_id);

create index if not exists idx_customer_rate_agreements_visibility
    on customer_rate_agreements (company_name, rate_visibility_restricted);

create index if not exists idx_customer_rate_agreements_contract_lanes
    on customer_rate_agreements using gin (contract_lanes);
