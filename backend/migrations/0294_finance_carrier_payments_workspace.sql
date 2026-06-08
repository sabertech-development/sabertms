-- Finance Carrier Payments production payables workspace.
--
-- Stores company-scoped carrier payable rows, payment run state, approval and
-- release evidence, and immutable run snapshots. This migration adds no STLoads
-- mutation, IBM deployment resource, build step, commit, or push.

create table if not exists finance_carrier_payment_runs (
    id uuid primary key,
    company_name text not null,
    run_key text not null,
    carrier_id uuid,
    carrier_name text,
    status text not null default 'draft',
    payment_state text not null default 'pending',
    payment_ids uuid[] not null default '{}',
    payment_count integer not null default 0,
    total_payment_amount numeric(14, 2) not null default 0,
    total_deduction_amount numeric(14, 2) not null default 0,
    blockers text[] not null default '{}',
    approved_at timestamptz,
    approved_by_user_id uuid,
    released_at timestamptz,
    released_by_user_id uuid,
    created_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    version integer not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_carrier_payment_runs_company_id_uidx
    on finance_carrier_payment_runs (company_name, id);

create unique index if not exists finance_carrier_payment_runs_company_key_uidx
    on finance_carrier_payment_runs (company_name, lower(run_key));

create unique index if not exists finance_carrier_payment_runs_idempotency_uidx
    on finance_carrier_payment_runs (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_carrier_payment_runs_queue_idx
    on finance_carrier_payment_runs (company_name, status, payment_state, updated_at desc, id);

create table if not exists finance_carrier_payments (
    id uuid primary key,
    company_name text not null,
    run_id uuid,
    carrier_id uuid,
    carrier_name text not null,
    load_id uuid,
    load_number text,
    payment_number text not null,
    payment_amount numeric(14, 2) not null default 0,
    deduction_amount numeric(14, 2) not null default 0,
    deduction_reason text,
    payment_method text not null default 'ach',
    payment_state text not null default 'pending',
    status text not null default 'draft',
    pod_required boolean not null default true,
    pod_received boolean not null default false,
    rate_confirmation_required boolean not null default true,
    rate_confirmation_received boolean not null default false,
    carrier_invoice_matched boolean not null default false,
    hold_reason text,
    blockers text[] not null default '{}',
    approved_at timestamptz,
    released_at timestamptz,
    version integer not null default 1,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_carrier_payments_company_id_uidx
    on finance_carrier_payments (company_name, id);

create unique index if not exists finance_carrier_payments_company_number_uidx
    on finance_carrier_payments (company_name, lower(payment_number));

create index if not exists finance_carrier_payments_run_idx
    on finance_carrier_payments (company_name, run_id, updated_at desc, id);

create index if not exists finance_carrier_payments_queue_idx
    on finance_carrier_payments (company_name, status, payment_state, updated_at desc, id);

create table if not exists finance_carrier_payment_run_versions (
    id uuid primary key,
    company_name text not null,
    run_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists finance_carrier_payment_run_versions_uidx
    on finance_carrier_payment_run_versions (company_name, run_id, version);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.carrier_payments.read'),
        ('search_admin', 'finance.carrier_payments.write'),
        ('search_admin', 'finance.carrier_payments.approve'),
        ('search_admin', 'finance.carrier_payments.release'),
        ('search_admin', 'finance.carrier_payments.export'),
        ('search_admin', 'finance.carrier_payments.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
