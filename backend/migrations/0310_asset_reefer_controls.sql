create table if not exists asset_reefer_controls (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    setpoint_f double precision,
    operating_mode text not null default 'off',
    fuel_state text not null default 'unknown',
    alarm_state text not null default 'none',
    temperature_min_f double precision,
    temperature_max_f double precision,
    command_available boolean not null default false,
    remote_commands_enabled boolean not null default false,
    provider_key text,
    last_command text,
    last_command_status text,
    last_command_error_code text,
    last_command_at timestamptz,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_reefer_controls_mode_check check (
        operating_mode in ('off', 'continuous', 'cycle_sentry', 'standby', 'defrost')
    ),
    constraint asset_reefer_controls_fuel_state_check check (
        fuel_state in ('unknown', 'empty', 'low', 'normal', 'full', 'charging')
    ),
    constraint asset_reefer_controls_alarm_state_check check (
        alarm_state in ('none', 'warning', 'critical', 'cleared', 'unknown')
    ),
    constraint asset_reefer_controls_command_status_check check (
        last_command_status is null
        or last_command_status in ('queued', 'sent', 'acknowledged', 'failed', 'rejected', 'unavailable')
    ),
    constraint asset_reefer_controls_setpoint_check check (
        setpoint_f is null or (setpoint_f >= -40 and setpoint_f <= 90)
    ),
    constraint asset_reefer_controls_temperature_range_check check (
        (temperature_min_f is null or (temperature_min_f >= -40 and temperature_min_f <= 90))
        and (temperature_max_f is null or (temperature_max_f >= -40 and temperature_max_f <= 90))
        and (temperature_min_f is null or temperature_max_f is null or temperature_min_f <= temperature_max_f)
    )
);

create unique index if not exists asset_reefer_controls_company_asset_idx
    on asset_reefer_controls(company_name, asset_id);

create index if not exists asset_reefer_controls_company_alarm_idx
    on asset_reefer_controls(company_name, alarm_state, updated_at desc);
