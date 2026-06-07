-- Finance Reporting production reporting center.
--
-- Stores local Saber TMS report run snapshots only. This migration adds no
-- STLoads mutation, IBM deployment resource, build step, commit, or push.

create table if not exists finance_report_runs (
    id uuid primary key,
    company_name text not null,
    report_key text not null,
    report_title text not null,
    status text not null default 'completed',
    date_from date not null,
    date_to date not null,
    filters jsonb not null default '{}'::jsonb,
    result_snapshot jsonb not null default '{}'::jsonb,
    row_count integer not null default 0,
    redaction_state text not null default 'financial_restricted',
    export_formats text[] not null default '{csv}',
    export_ready boolean not null default true,
    error_code text,
    run_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    correlation_id text,
    created_at timestamptz not null default now(),
    completed_at timestamptz
);

alter table finance_report_runs
    add column if not exists company_name text,
    add column if not exists report_key text,
    add column if not exists report_title text,
    add column if not exists status text not null default 'completed',
    add column if not exists date_from date,
    add column if not exists date_to date,
    add column if not exists filters jsonb not null default '{}'::jsonb,
    add column if not exists result_snapshot jsonb not null default '{}'::jsonb,
    add column if not exists row_count integer not null default 0,
    add column if not exists redaction_state text not null default 'financial_restricted',
    add column if not exists export_formats text[] not null default '{csv}',
    add column if not exists export_ready boolean not null default true,
    add column if not exists error_code text,
    add column if not exists run_by_user_id uuid,
    add column if not exists idempotency_key text,
    add column if not exists request_hash text,
    add column if not exists correlation_id text,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists completed_at timestamptz;

create unique index if not exists finance_report_runs_company_id_uidx
    on finance_report_runs (company_name, id);

create unique index if not exists finance_report_runs_company_idempotency_uidx
    on finance_report_runs (company_name, report_key, idempotency_key)
    where idempotency_key is not null;

create index if not exists finance_report_runs_company_catalog_idx
    on finance_report_runs (company_name, report_key, created_at desc, id);

create index if not exists finance_report_runs_company_status_idx
    on finance_report_runs (company_name, status, export_ready, created_at desc, id);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.reporting.read'),
        ('search_admin', 'finance.reporting.run'),
        ('search_admin', 'finance.reporting.export'),
        ('search_admin', 'finance.reporting.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
