create table if not exists customer_sla_calendars (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null,
    location_id uuid,
    calendar_scope text not null,
    timezone text not null,
    business_hours jsonb not null default '{}'::jsonb,
    weekend_days text[] not null default '{}',
    holiday_dates date[] not null default '{}',
    quiet_hours jsonb not null default '{}'::jsonb,
    emergency_contact_windows jsonb not null default '[]'::jsonb,
    inherits_from_customer boolean not null default false,
    inherited_calendar_id uuid,
    applies_to_tracking_sla boolean not null default true,
    applies_to_task_sla boolean not null default true,
    applies_to_tender_sla boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_sla_calendars_scope_check check (
        calendar_scope in ('customer', 'location')
    ),
    constraint customer_sla_calendars_timezone_present check (
        length(trim(timezone)) > 0
    ),
    constraint customer_sla_calendars_scope_location_check check (
        (calendar_scope = 'customer' and location_id is null and inherits_from_customer = false)
        or
        (calendar_scope = 'location' and location_id is not null)
    ),
    constraint customer_sla_calendars_target_check check (
        applies_to_tracking_sla or applies_to_task_sla or applies_to_tender_sla
    )
);

create unique index if not exists customer_sla_calendars_company_customer_scope_idx
    on customer_sla_calendars (company_name, customer_id)
    where calendar_scope = 'customer';

create unique index if not exists customer_sla_calendars_company_location_idx
    on customer_sla_calendars (company_name, customer_id, location_id)
    where calendar_scope = 'location';

create index if not exists customer_sla_calendars_company_customer_lookup_idx
    on customer_sla_calendars (company_name, customer_id, calendar_scope);
