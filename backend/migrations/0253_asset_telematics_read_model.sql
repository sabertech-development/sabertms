-- Asset telematics latest read model backing GET /api/assets/:id/telematics.

create table if not exists asset_telematics_read_models (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    provider_key text,
    device_id text,
    last_ping_at timestamptz,
    location_label text,
    latitude double precision,
    longitude double precision,
    odometer_miles bigint,
    engine_hours bigint,
    reefer_temperature_f double precision,
    door_sensor_status text,
    fuel_level_percent double precision,
    battery_state text,
    provider_health text,
    signal_health text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_telematics_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_telematics_provider_key_safe check (
        provider_key is null
        or provider_key ~ '^[A-Za-z0-9_ -]{1,80}$'
    ),
    constraint asset_telematics_coordinates_valid check (
        (latitude is null or (latitude >= -90 and latitude <= 90))
        and (longitude is null or (longitude >= -180 and longitude <= 180))
    ),
    constraint asset_telematics_meters_valid check (
        (odometer_miles is null or odometer_miles >= 0)
        and (engine_hours is null or engine_hours >= 0)
    ),
    constraint asset_telematics_fuel_valid check (
        fuel_level_percent is null
        or (fuel_level_percent >= 0 and fuel_level_percent <= 100)
    ),
    constraint asset_telematics_door_sensor_check check (
        door_sensor_status is null
        or door_sensor_status in ('open', 'closed', 'unknown', 'fault')
    ),
    constraint asset_telematics_battery_state_check check (
        battery_state is null
        or battery_state in ('normal', 'low', 'critical', 'charging', 'unknown')
    ),
    constraint asset_telematics_provider_health_check check (
        provider_health is null
        or provider_health in ('healthy', 'degraded', 'failed', 'offline', 'stale', 'unknown')
    ),
    constraint asset_telematics_signal_health_check check (
        signal_health is null
        or signal_health in ('healthy', 'degraded', 'failed', 'offline', 'stale', 'unknown')
    )
);

create unique index if not exists asset_telematics_company_asset_idx
    on asset_telematics_read_models(company_name, asset_id);

create index if not exists asset_telematics_company_ping_idx
    on asset_telematics_read_models(company_name, last_ping_at desc, asset_id);

create index if not exists asset_telematics_company_provider_health_idx
    on asset_telematics_read_models(company_name, provider_health, signal_health, updated_at desc)
    where provider_health in ('degraded', 'failed', 'offline', 'stale')
       or signal_health in ('degraded', 'failed', 'offline', 'stale');
