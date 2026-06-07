-- Finance Rates production pricing workspace.
--
-- Local Saber TMS pricing records only. This migration adds no STLoads
-- mutation, IBM deployment resource, build step, commit, or push behavior.

create table if not exists finance_rates (
    id uuid primary key,
    company_name text not null,
    customer_id uuid,
    customer_name text not null,
    carrier_id uuid,
    carrier_name text,
    origin text not null,
    destination text not null,
    equipment text not null,
    mode text not null default 'truckload',
    service_level text,
    currency text not null default 'USD',
    sell_amount numeric(12, 2) not null,
    cost_amount numeric(12, 2),
    margin_amount numeric(12, 2),
    margin_percent numeric(7, 4),
    effective_date date not null,
    expiration_date date,
    effective_status text not null default 'pending',
    approval_state text not null default 'pending',
    version integer not null default 1,
    source text not null default 'manual',
    notes text,
    archived_at timestamptz,
    created_by_user_id uuid,
    approved_by_user_id uuid,
    approved_at timestamptz,
    rejected_by_user_id uuid,
    rejected_at timestamptz,
    rejection_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint finance_rates_amounts_check check (sell_amount >= 0 and (cost_amount is null or cost_amount >= 0)),
    constraint finance_rates_date_window_check check (expiration_date is null or expiration_date >= effective_date),
    constraint finance_rates_approval_state_check check (approval_state in ('pending', 'approved', 'rejected')),
    constraint finance_rates_effective_status_check check (effective_status in ('draft', 'pending', 'active', 'expired', 'archived'))
);

alter table finance_rates
    add column if not exists company_name text,
    add column if not exists customer_id uuid,
    add column if not exists customer_name text,
    add column if not exists carrier_id uuid,
    add column if not exists carrier_name text,
    add column if not exists origin text,
    add column if not exists destination text,
    add column if not exists equipment text,
    add column if not exists mode text not null default 'truckload',
    add column if not exists service_level text,
    add column if not exists currency text not null default 'USD',
    add column if not exists sell_amount numeric(12, 2),
    add column if not exists cost_amount numeric(12, 2),
    add column if not exists margin_amount numeric(12, 2),
    add column if not exists margin_percent numeric(7, 4),
    add column if not exists effective_date date,
    add column if not exists expiration_date date,
    add column if not exists effective_status text not null default 'pending',
    add column if not exists approval_state text not null default 'pending',
    add column if not exists version integer not null default 1,
    add column if not exists source text not null default 'manual',
    add column if not exists notes text,
    add column if not exists archived_at timestamptz,
    add column if not exists created_by_user_id uuid,
    add column if not exists approved_by_user_id uuid,
    add column if not exists approved_at timestamptz,
    add column if not exists rejected_by_user_id uuid,
    add column if not exists rejected_at timestamptz,
    add column if not exists rejection_reason text,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

create unique index if not exists finance_rates_company_id_uidx
    on finance_rates (company_name, id);

create index if not exists finance_rates_company_filters_idx
    on finance_rates (
        company_name,
        approval_state,
        effective_status,
        lower(customer_name),
        lower(coalesce(carrier_name, '')),
        lower(origin),
        lower(destination),
        lower(equipment),
        effective_date desc,
        id
    );

create unique index if not exists finance_rates_company_lane_effective_uidx
    on finance_rates (
        company_name,
        lower(customer_name),
        lower(coalesce(carrier_name, '')),
        lower(origin),
        lower(destination),
        lower(equipment),
        effective_date,
        coalesce(expiration_date, date '9999-12-31')
    )
    where archived_at is null;

create table if not exists finance_rate_versions (
    id uuid primary key,
    company_name text not null,
    rate_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_rate_versions_company_rate_version_uidx
    on finance_rate_versions (company_name, rate_id, version);

create index if not exists finance_rate_versions_company_rate_idx
    on finance_rate_versions (company_name, rate_id, created_at desc);

create table if not exists finance_rate_import_batches (
    id uuid primary key,
    company_name text not null,
    validation_token text not null,
    idempotency_key text,
    request_hash text not null,
    accepted_count integer not null default 0,
    rejected_count integer not null default 0,
    created_count integer not null default 0,
    status text not null default 'validated',
    response_snapshot jsonb not null default '{}'::jsonb,
    created_by_user_id uuid,
    created_at timestamptz not null default now(),
    imported_at timestamptz
);

create unique index if not exists finance_rate_import_batches_company_token_uidx
    on finance_rate_import_batches (company_name, validation_token);

create unique index if not exists finance_rate_import_batches_company_idempotency_uidx
    on finance_rate_import_batches (company_name, idempotency_key)
    where idempotency_key is not null;

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.rates.read'),
        ('search_admin', 'finance.rates.write'),
        ('search_admin', 'finance.rates.approve'),
        ('search_admin', 'finance.rates.margin'),
        ('search_admin', 'finance.rates.export')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
