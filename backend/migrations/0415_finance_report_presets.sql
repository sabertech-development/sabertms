-- Finance Reporting saved presets.
--
-- Stores company-scoped report filter presets owned by reporting users. This
-- migration adds no STLoads mutation, IBM deployment resource, build step,
-- commit, or push.

create table if not exists finance_report_presets (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null,
    name text not null,
    report_key text not null,
    filters jsonb not null default '{}'::jsonb,
    date_from date,
    date_to date,
    format text not null default 'csv',
    shared boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    last_used_at timestamptz
);

alter table finance_report_presets
    add column if not exists company_name text,
    add column if not exists owner_user_id uuid,
    add column if not exists name text,
    add column if not exists report_key text,
    add column if not exists filters jsonb not null default '{}'::jsonb,
    add column if not exists date_from date,
    add column if not exists date_to date,
    add column if not exists format text not null default 'csv',
    add column if not exists shared boolean not null default false,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now(),
    add column if not exists last_used_at timestamptz;

do $$
begin
    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_presets_name_chk'
    ) then
        alter table finance_report_presets
            add constraint finance_report_presets_name_chk
            check (length(btrim(name)) between 1 and 120)
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_presets_format_chk'
    ) then
        alter table finance_report_presets
            add constraint finance_report_presets_format_chk
            check (format in ('csv'))
            not valid;
    end if;

    if not exists (
        select 1 from pg_constraint
        where conname = 'finance_report_presets_date_range_chk'
    ) then
        alter table finance_report_presets
            add constraint finance_report_presets_date_range_chk
            check (date_from is null or date_to is null or date_to >= date_from)
            not valid;
    end if;
end $$;

create unique index if not exists finance_report_presets_company_owner_name_uidx
    on finance_report_presets (company_name, owner_user_id, lower(btrim(name)));

create index if not exists finance_report_presets_company_visible_idx
    on finance_report_presets (company_name, shared, updated_at desc, id);

create index if not exists finance_report_presets_company_report_idx
    on finance_report_presets (company_name, report_key, updated_at desc, id);
