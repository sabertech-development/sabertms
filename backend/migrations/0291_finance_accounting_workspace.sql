-- Finance Accounting production billing and receivables workspace.
--
-- Stores company-scoped invoice packets and immutable invoice snapshots only.
-- This migration adds no STLoads mutation, IBM deployment resource, build step,
-- commit, or push.

create table if not exists finance_accounting_invoices (
    id uuid primary key,
    company_name text not null,
    customer_id uuid,
    customer_name text not null,
    load_id uuid,
    load_number text,
    invoice_number text not null,
    status text not null default 'draft',
    billing_state text not null default 'billing_hold',
    payment_state text not null default 'open',
    aging_bucket text not null default 'current',
    currency text not null default 'USD',
    invoice_amount numeric(14, 2) not null default 0,
    accessorial_amount numeric(14, 2) not null default 0,
    submitted_at timestamptz,
    voided_at timestamptz,
    void_reason text,
    document_checklist jsonb not null default '{}'::jsonb,
    packet_snapshot jsonb not null default '{}'::jsonb,
    blockers text[] not null default '{}',
    version integer not null default 1,
    created_by_user_id uuid,
    submitted_by_user_id uuid,
    voided_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table finance_accounting_invoices
    add column if not exists company_name text,
    add column if not exists customer_id uuid,
    add column if not exists customer_name text,
    add column if not exists load_id uuid,
    add column if not exists load_number text,
    add column if not exists invoice_number text,
    add column if not exists status text not null default 'draft',
    add column if not exists billing_state text not null default 'billing_hold',
    add column if not exists payment_state text not null default 'open',
    add column if not exists aging_bucket text not null default 'current',
    add column if not exists currency text not null default 'USD',
    add column if not exists invoice_amount numeric(14, 2) not null default 0,
    add column if not exists accessorial_amount numeric(14, 2) not null default 0,
    add column if not exists submitted_at timestamptz,
    add column if not exists voided_at timestamptz,
    add column if not exists void_reason text,
    add column if not exists document_checklist jsonb not null default '{}'::jsonb,
    add column if not exists packet_snapshot jsonb not null default '{}'::jsonb,
    add column if not exists blockers text[] not null default '{}',
    add column if not exists version integer not null default 1,
    add column if not exists created_by_user_id uuid,
    add column if not exists submitted_by_user_id uuid,
    add column if not exists voided_by_user_id uuid,
    add column if not exists idempotency_key text,
    add column if not exists request_hash text,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

create unique index if not exists finance_accounting_invoices_company_id_uidx
    on finance_accounting_invoices (company_name, id);

create unique index if not exists finance_accounting_invoices_company_number_uidx
    on finance_accounting_invoices (company_name, lower(invoice_number));

create unique index if not exists finance_accounting_invoices_company_idempotency_uidx
    on finance_accounting_invoices (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_accounting_invoices_queue_idx
    on finance_accounting_invoices (company_name, billing_state, status, updated_at desc, id);

create index if not exists finance_accounting_invoices_customer_idx
    on finance_accounting_invoices (company_name, customer_name, aging_bucket, payment_state);

create table if not exists finance_accounting_invoice_versions (
    id uuid primary key,
    company_name text not null,
    invoice_id uuid not null,
    version integer not null,
    snapshot jsonb not null,
    changed_by_user_id uuid,
    change_reason text,
    operation text not null,
    created_at timestamptz not null default now()
);

alter table finance_accounting_invoice_versions
    add column if not exists company_name text,
    add column if not exists invoice_id uuid,
    add column if not exists version integer,
    add column if not exists snapshot jsonb not null default '{}'::jsonb,
    add column if not exists changed_by_user_id uuid,
    add column if not exists change_reason text,
    add column if not exists operation text,
    add column if not exists created_at timestamptz not null default now();

create unique index if not exists finance_accounting_invoice_versions_uidx
    on finance_accounting_invoice_versions (company_name, invoice_id, version);

create index if not exists finance_accounting_invoice_versions_lookup_idx
    on finance_accounting_invoice_versions (company_name, invoice_id, created_at desc);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.accounting.read'),
        ('search_admin', 'finance.accounting.write'),
        ('search_admin', 'finance.accounting.submit'),
        ('search_admin', 'finance.accounting.void'),
        ('search_admin', 'finance.accounting.export'),
        ('search_admin', 'finance.accounting.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
