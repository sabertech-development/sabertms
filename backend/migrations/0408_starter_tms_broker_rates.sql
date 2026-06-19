create table if not exists starter_tms_broker_rate_configs (
    company_name text primary key,
    pricing_mode text not null default 'per_mile',
    currency text not null default 'USD',
    linehaul_rate_cents_per_mile bigint not null default 250,
    minimum_charge_cents bigint not null default 75000,
    fuel_surcharge_basis_points integer not null default 1500,
    accessorial_policy text not null default 'approval_required',
    quote_expiration_days smallint not null default 7,
    rate_confirmation_required boolean not null default true,
    customer_quote_terms text,
    updated_by_user_id uuid references users(id),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint starter_tms_broker_rates_pricing_mode_check
        check (pricing_mode in ('manual_quote', 'per_mile', 'minimum_plus_mileage')),
    constraint starter_tms_broker_rates_currency_check
        check (currency in ('USD', 'CAD')),
    constraint starter_tms_broker_rates_linehaul_check
        check (linehaul_rate_cents_per_mile >= 0 and linehaul_rate_cents_per_mile <= 100000),
    constraint starter_tms_broker_rates_minimum_check
        check (minimum_charge_cents >= 0 and minimum_charge_cents <= 100000000),
    constraint starter_tms_broker_rates_fuel_check
        check (fuel_surcharge_basis_points >= 0 and fuel_surcharge_basis_points <= 10000),
    constraint starter_tms_broker_rates_accessorial_policy_check
        check (accessorial_policy in ('approval_required', 'pass_through', 'included')),
    constraint starter_tms_broker_rates_quote_expiration_check
        check (quote_expiration_days >= 1 and quote_expiration_days <= 90),
    constraint starter_tms_broker_rates_terms_length_check
        check (customer_quote_terms is null or length(customer_quote_terms) <= 500)
);

create table if not exists starter_tms_broker_rate_config_audit (
    id uuid primary key,
    company_name text not null,
    user_id uuid references users(id),
    operation text not null,
    route text not null,
    idempotency_key text,
    changed_fields text[] not null default array[]::text[],
    before_values jsonb not null default '{}'::jsonb,
    after_values jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now()
);

create unique index if not exists starter_tms_broker_rates_audit_company_idempotency_idx
    on starter_tms_broker_rate_config_audit(company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists starter_tms_broker_rates_audit_company_created_idx
    on starter_tms_broker_rate_config_audit(company_name, created_at desc);
