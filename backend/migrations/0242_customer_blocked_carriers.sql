create table if not exists customer_blocked_carriers (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    carrier_id uuid not null,
    block_reason text not null,
    effective_date date not null,
    expiration_date date,
    approver_user_id uuid not null,
    override_allowed boolean not null default false,
    override_reason text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_blocked_carriers_company_customer_carrier_unique unique (company_name, customer_id, carrier_id),
    constraint customer_blocked_carriers_reason_check check (length(trim(block_reason)) > 0),
    constraint customer_blocked_carriers_date_range_check check (expiration_date is null or expiration_date >= effective_date),
    constraint customer_blocked_carriers_override_reason_check check (override_allowed = false or override_reason is not null)
);

create index if not exists customer_blocked_carriers_customer_idx
    on customer_blocked_carriers (company_name, customer_id);

create index if not exists customer_blocked_carriers_carrier_idx
    on customer_blocked_carriers (company_name, carrier_id);

create index if not exists customer_blocked_carriers_active_idx
    on customer_blocked_carriers (company_name, customer_id, carrier_id, effective_date, expiration_date);
