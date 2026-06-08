-- Finance Fuel production fuel-management workspace.
--
-- Stores company-scoped fuel transactions, import/correction state, IFTA
-- handoff readiness, and immutable transaction snapshots. This migration adds
-- no STLoads mutation, IBM deployment resource, build step, commit, or push.

create table if not exists finance_fuel_transactions (
    id uuid primary key,
    company_name text not null,
    transaction_number text not null,
    fuel_card_transaction_id text,
    fuel_card_last_four text,
    unit_id uuid,
    unit_number text,
    driver_id uuid,
    driver_name text,
    load_id uuid,
    load_number text,
    transaction_date text,
    jurisdiction text,
    gallons numeric(14, 2) not null default 0,
    total_amount numeric(14, 2) not null default 0,
    status text not null default 'exception',
    source text not null default 'manual_receipt',
    receipt_attached boolean not null default false,
    ifta_ready boolean not null default false,
    blockers text[] not null default '{}',
    created_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    version integer not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_fuel_transactions_company_id_uidx
    on finance_fuel_transactions (company_name, id);

create unique index if not exists finance_fuel_transactions_company_number_uidx
    on finance_fuel_transactions (company_name, lower(transaction_number));

create unique index if not exists finance_fuel_transactions_idempotency_uidx
    on finance_fuel_transactions (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_fuel_transactions_queue_idx
    on finance_fuel_transactions (company_name, status, ifta_ready, updated_at desc, id);

create table if not exists finance_fuel_transaction_versions (
    id uuid primary key,
    company_name text not null,
    fuel_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_fuel_transaction_versions_uidx
    on finance_fuel_transaction_versions (company_name, fuel_id, version);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.fuel.read'),
        ('search_admin', 'finance.fuel.write'),
        ('search_admin', 'finance.fuel.import'),
        ('search_admin', 'finance.fuel.export'),
        ('search_admin', 'finance.fuel.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
