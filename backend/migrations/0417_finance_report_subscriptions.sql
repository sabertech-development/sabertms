-- Finance Reporting subscriptions and alerts.
--
-- Stores company-scoped reporting notification subscriptions. This migration
-- adds no STLoads mutation, IBM deployment resource, build step, commit, or push.

create table if not exists finance_report_subscriptions (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null,
    name text not null,
    report_key text,
    event_type text not null,
    threshold jsonb not null default '{}'::jsonb,
    target_scope text not null default 'user',
    enabled boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table finance_report_subscriptions
    add column if not exists company_name text,
    add column if not exists owner_user_id uuid,
    add column if not exists name text,
    add column if not exists report_key text,
    add column if not exists event_type text,
    add column if not exists threshold jsonb not null default '{}'::jsonb,
    add column if not exists target_scope text not null default 'user',
    add column if not exists enabled boolean not null default true,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

do $$
begin
    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_subscriptions_name_chk'
    ) then
        alter table finance_report_subscriptions
            add constraint finance_report_subscriptions_name_chk
            check (length(btrim(name)) between 1 and 120)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_subscriptions_event_type_chk'
    ) then
        alter table finance_report_subscriptions
            add constraint finance_report_subscriptions_event_type_chk
            check (event_type in ('report_ready', 'failed', 'threshold_exceeded', 'anomaly', 'export_expiring'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_subscriptions_target_scope_chk'
    ) then
        alter table finance_report_subscriptions
            add constraint finance_report_subscriptions_target_scope_chk
            check (target_scope in ('user', 'team', 'role'))
            not valid;
    end if;
end $$;

create index if not exists finance_report_subscriptions_company_owner_idx
    on finance_report_subscriptions (company_name, owner_user_id, updated_at desc, id);

create index if not exists finance_report_subscriptions_company_event_idx
    on finance_report_subscriptions (company_name, event_type, enabled, id);
