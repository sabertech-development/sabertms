create table if not exists asset_reefer_temperature_readings (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    temperature_f double precision not null,
    setpoint_f double precision,
    source text not null default 'manual',
    recorded_at timestamptz not null,
    probe text not null,
    alarm_state text not null default 'none',
    state_label text not null,
    tracking_event_id text,
    task_id text,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_reefer_temperature_readings_temperature_check check (
        temperature_f >= -40 and temperature_f <= 90
    ),
    constraint asset_reefer_temperature_readings_setpoint_check check (
        setpoint_f is null or (setpoint_f >= -40 and setpoint_f <= 90)
    ),
    constraint asset_reefer_temperature_readings_source_check check (
        source in ('manual', 'telematics', 'provider', 'import', 'tracking')
    ),
    constraint asset_reefer_temperature_readings_alarm_state_check check (
        alarm_state in ('none', 'warning', 'critical', 'cleared', 'unknown')
    ),
    constraint asset_reefer_temperature_readings_exception_links_check check (
        alarm_state not in ('warning', 'critical')
        or (tracking_event_id is not null and task_id is not null)
    )
);

create index if not exists asset_reefer_temperature_readings_company_asset_idx
    on asset_reefer_temperature_readings(company_name, asset_id, recorded_at desc);

create index if not exists asset_reefer_temperature_readings_exception_idx
    on asset_reefer_temperature_readings(company_name, alarm_state, recorded_at desc)
    where alarm_state in ('warning', 'critical');
