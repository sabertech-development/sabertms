create table if not exists location_hours (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    timezone text,
    standard_business_hours text not null default '{}',
    shipping_hours text not null default '{}',
    receiving_hours text not null default '{}',
    appointment_hours text not null default '{}',
    guard_shack_hours text not null default '{}',
    lunch_windows text not null default '[]',
    weekends text not null default '{}',
    holidays text not null default '[]',
    blackout_dates text not null default '[]',
    temporary_closures text not null default '[]',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_hours_timezone_check check (
        timezone is null
        or timezone in (
            'America/Chicago',
            'America/New_York',
            'America/Denver',
            'America/Los_Angeles'
        )
    ),
    constraint location_hours_standard_business_hours_json_check check (standard_business_hours::jsonb is not null),
    constraint location_hours_shipping_hours_json_check check (shipping_hours::jsonb is not null),
    constraint location_hours_receiving_hours_json_check check (receiving_hours::jsonb is not null),
    constraint location_hours_appointment_hours_json_check check (appointment_hours::jsonb is not null),
    constraint location_hours_guard_shack_hours_json_check check (guard_shack_hours::jsonb is not null),
    constraint location_hours_lunch_windows_json_check check (lunch_windows::jsonb is not null),
    constraint location_hours_weekends_json_check check (weekends::jsonb is not null),
    constraint location_hours_holidays_json_check check (holidays::jsonb is not null),
    constraint location_hours_blackout_dates_json_check check (blackout_dates::jsonb is not null),
    constraint location_hours_temporary_closures_json_check check (temporary_closures::jsonb is not null)
);

create unique index if not exists location_hours_company_location_uidx
    on location_hours(company_name, location_id);

create index if not exists location_hours_company_updated_idx
    on location_hours(company_name, updated_at desc, location_id);

-- Rollback/forward-fix note:
-- This table is additive and company scoped. Routine rollback can leave rows in
-- place because no existing route depends on dropping them; forward-fix by
-- correcting route code or data validation and preserving audit evidence.
