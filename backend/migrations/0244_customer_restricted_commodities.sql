create table if not exists customer_restricted_commodities (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    commodity_name text not null,
    restriction_type text not null,
    handling_rule text not null,
    effective_date date,
    expiration_date date,
    approval_required boolean not null default false,
    approver_role text,
    override_allowed boolean not null default false,
    override_reason_required boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_restricted_commodities_company_customer_name_unique unique (company_name, customer_id, commodity_name),
    constraint customer_restricted_commodities_type_check check (restriction_type in ('block', 'warn', 'approval_required')),
    constraint customer_restricted_commodities_name_check check (length(trim(commodity_name)) > 0),
    constraint customer_restricted_commodities_rule_check check (length(trim(handling_rule)) > 0),
    constraint customer_restricted_commodities_date_range_check check (expiration_date is null or effective_date is null or expiration_date >= effective_date),
    constraint customer_restricted_commodities_approval_check check (approval_required = false or approver_role is not null)
);

create index if not exists customer_restricted_commodities_customer_idx
    on customer_restricted_commodities (company_name, customer_id);

create index if not exists customer_restricted_commodities_active_idx
    on customer_restricted_commodities (company_name, customer_id, commodity_name, effective_date, expiration_date);
