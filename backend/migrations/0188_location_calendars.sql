create table if not exists location_calendars (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    timezone text,
    holidays text not null default '[]',
    temporary_closures text not null default '[]',
    blackout_dates text not null default '[]',
    special_operating_windows text not null default '[]',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_calendars_timezone_check check (
        timezone is null
        or timezone in (
            'America/Chicago',
            'America/New_York',
            'America/Denver',
            'America/Los_Angeles'
        )
    ),
    constraint location_calendars_holidays_json_check check (holidays::jsonb is not null),
    constraint location_calendars_temporary_closures_json_check check (temporary_closures::jsonb is not null),
    constraint location_calendars_blackout_dates_json_check check (blackout_dates::jsonb is not null),
    constraint location_calendars_special_operating_windows_json_check check (special_operating_windows::jsonb is not null)
);

create unique index if not exists location_calendars_company_location_uidx
    on location_calendars(company_name, location_id);

create index if not exists location_calendars_company_updated_idx
    on location_calendars(company_name, updated_at desc, location_id);

-- Rollback/forward-fix note:
-- This table is additive and company scoped. Routine rollback can leave rows in
-- place because no existing route depends on dropping them; forward-fix by
-- correcting route code or data validation and preserving audit evidence.
