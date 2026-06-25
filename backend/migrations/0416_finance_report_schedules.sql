-- Finance Reporting schedules.
--
-- Stores company-scoped scheduled report definitions. This migration adds no
-- STLoads mutation, IBM deployment resource, build step, commit, or push.

create table if not exists finance_report_schedules (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null,
    name text not null,
    report_key text not null,
    filters jsonb not null default '{}'::jsonb,
    recurrence text not null,
    timezone text not null default 'UTC',
    recipients jsonb not null default '[]'::jsonb,
    format text not null default 'csv',
    paused boolean not null default false,
    next_run_at timestamptz,
    last_run_at timestamptz,
    last_failure_code text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table finance_report_schedules
    add column if not exists company_name text,
    add column if not exists owner_user_id uuid,
    add column if not exists name text,
    add column if not exists report_key text,
    add column if not exists filters jsonb not null default '{}'::jsonb,
    add column if not exists recurrence text,
    add column if not exists timezone text not null default 'UTC',
    add column if not exists recipients jsonb not null default '[]'::jsonb,
    add column if not exists format text not null default 'csv',
    add column if not exists paused boolean not null default false,
    add column if not exists next_run_at timestamptz,
    add column if not exists last_run_at timestamptz,
    add column if not exists last_failure_code text,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

do $$
begin
    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_schedules_name_chk'
    ) then
        alter table finance_report_schedules
            add constraint finance_report_schedules_name_chk
            check (length(btrim(name)) between 1 and 120)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_schedules_recurrence_chk'
    ) then
        alter table finance_report_schedules
            add constraint finance_report_schedules_recurrence_chk
            check (recurrence in ('daily', 'weekly', 'monthly'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_schedules_format_chk'
    ) then
        alter table finance_report_schedules
            add constraint finance_report_schedules_format_chk
            check (format in ('csv'))
            not valid;
    end if;
end $$;

create index if not exists finance_report_schedules_company_owner_idx
    on finance_report_schedules (company_name, owner_user_id, updated_at desc, id);

create index if not exists finance_report_schedules_company_next_run_idx
    on finance_report_schedules (company_name, paused, next_run_at, id)
    where paused = false;
