create table if not exists customer_holiday_calendar_imports (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    actor_user_id uuid,
    import_name text,
    import_timezone text not null,
    import_status text not null,
    accepted_count integer not null default 0,
    rejected_count integer not null default 0,
    duplicate_count integer not null default 0,
    timezone_conflict_count integer not null default 0,
    inactive_count integer not null default 0,
    customer_holiday_count integer not null default 0,
    location_holiday_count integer not null default 0,
    preview_payload jsonb not null default '{}'::jsonb,
    applied_calendar_ids uuid[] not null default '{}',
    idempotency_key text,
    correlation_id text,
    created_at timestamptz not null default now(),
    constraint customer_holiday_calendar_imports_status_check check (
        import_status in ('preview', 'executed', 'rejected')
    ),
    constraint customer_holiday_calendar_imports_counts_check check (
        accepted_count >= 0
        and rejected_count >= 0
        and duplicate_count >= 0
        and timezone_conflict_count >= 0
        and inactive_count >= 0
        and customer_holiday_count >= 0
        and location_holiday_count >= 0
    ),
    constraint customer_holiday_calendar_imports_timezone_present check (
        length(trim(import_timezone)) > 0
    )
);

create index if not exists idx_customer_holiday_calendar_imports_customer
    on customer_holiday_calendar_imports(company_name, customer_id, created_at desc);

create index if not exists idx_customer_holiday_calendar_imports_actor
    on customer_holiday_calendar_imports(company_name, actor_user_id, created_at desc);
