-- Finance IFTA production fuel-tax workspace.
--
-- Stores company-scoped IFTA periods, jurisdiction summaries, fuel and trip
-- evidence links, closeout state, and immutable period snapshots. This
-- migration adds no STLoads mutation, IBM deployment resource, build step,
-- commit, or push.

create table if not exists finance_ifta_periods (
    id uuid primary key,
    company_name text not null,
    period_key text not null,
    status text not null default 'open',
    date_start text,
    date_end text,
    unit_ids uuid[] not null default '{}',
    driver_ids uuid[] not null default '{}',
    fuel_purchase_ids uuid[] not null default '{}',
    trip_evidence_refs text[] not null default '{}',
    jurisdiction_summary jsonb not null default '[]'::jsonb,
    total_miles numeric(14, 2) not null default 0,
    total_fuel_gallons numeric(14, 2) not null default 0,
    tax_due numeric(14, 2) not null default 0,
    blockers text[] not null default '{}',
    recalculated_at timestamptz,
    recalculated_by_user_id uuid,
    closed_at timestamptz,
    closed_by_user_id uuid,
    created_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    version integer not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_ifta_periods_company_id_uidx
    on finance_ifta_periods (company_name, id);

create unique index if not exists finance_ifta_periods_company_key_uidx
    on finance_ifta_periods (company_name, lower(period_key));

create unique index if not exists finance_ifta_periods_idempotency_uidx
    on finance_ifta_periods (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_ifta_periods_queue_idx
    on finance_ifta_periods (company_name, status, updated_at desc, id);

create index if not exists finance_ifta_periods_date_window_idx
    on finance_ifta_periods (company_name, date_start, date_end)
    where date_start is not null and date_end is not null;

create table if not exists finance_ifta_period_versions (
    id uuid primary key,
    company_name text not null,
    period_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_ifta_period_versions_uidx
    on finance_ifta_period_versions (company_name, period_id, version);

create table if not exists finance_ifta_idempotency (
    id uuid primary key,
    company_name text not null,
    route text not null,
    idempotency_key text not null,
    request_hash text not null,
    response_status integer,
    response_body jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_ifta_idempotency_route_key_uidx
    on finance_ifta_idempotency (company_name, route, idempotency_key);

create index if not exists finance_ifta_idempotency_created_idx
    on finance_ifta_idempotency (company_name, route, created_at desc);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.ifta.read'),
        ('search_admin', 'finance.ifta.write'),
        ('search_admin', 'finance.ifta.recalculate'),
        ('search_admin', 'finance.ifta.close'),
        ('search_admin', 'finance.ifta.export'),
        ('search_admin', 'finance.ifta.restricted'),
        ('search_admin', 'finance.ifta.support'),
        ('ifta_operator', 'finance.ifta.read'),
        ('ifta_finance_manager', 'finance.ifta.read'),
        ('ifta_finance_manager', 'finance.ifta.write'),
        ('ifta_finance_manager', 'finance.ifta.recalculate'),
        ('ifta_finance_manager', 'finance.ifta.close'),
        ('ifta_finance_manager', 'finance.ifta.export'),
        ('ifta_compliance_reviewer', 'finance.ifta.read'),
        ('ifta_compliance_reviewer', 'finance.ifta.close'),
        ('ifta_restricted_user', 'finance.ifta.read'),
        ('ifta_restricted_user', 'finance.ifta.restricted'),
        ('ifta_support_admin', 'finance.ifta.read'),
        ('ifta_support_admin', 'finance.ifta.support'),
        ('ifta_read_only_auditor', 'finance.ifta.read')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
