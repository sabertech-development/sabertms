create table if not exists tracking_customer_visibility_rules (
    rule_id uuid primary key default gen_random_uuid(),
    company_name text not null,
    customer_name text not null,
    share_eta boolean not null default true,
    share_status boolean not null default true,
    share_public_notes boolean not null default true,
    share_city_state_location boolean not null default true,
    share_precise_coordinates boolean not null default false,
    share_driver_contact boolean not null default false,
    share_carrier_contact boolean not null default false,
    share_internal_exceptions boolean not null default false,
    share_financials boolean not null default false,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique(company_name, customer_name)
);

create index if not exists tracking_customer_visibility_rules_company_customer_idx
    on tracking_customer_visibility_rules(company_name, lower(customer_name));
