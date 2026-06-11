-- Asset telematics webhook intake for provider pings, location events, odometer events,
-- reefer readings, alarms, and device health.

create table if not exists asset_telematics_webhook_events (
    id uuid primary key,
    company_name text not null,
    provider_key text not null,
    provider_event_id text not null,
    event_type text not null,
    asset_id uuid references assets(id) on delete set null,
    unit_number text,
    device_id text,
    occurred_at timestamptz not null,
    received_at timestamptz not null default now(),
    signature_validated boolean not null default false,
    shared_secret_validated boolean not null default false,
    duplicate boolean not null default false,
    location_label text,
    latitude double precision,
    longitude double precision,
    odometer_miles bigint,
    engine_hours bigint,
    reefer_temperature_f double precision,
    alarm_code text,
    alarm_severity text,
    device_health text,
    payload_summary jsonb not null default '{}'::jsonb,
    processed_at timestamptz,
    audit_event_id uuid,
    created_at timestamptz not null default now(),
    constraint asset_telematics_webhook_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_telematics_webhook_provider_key_not_blank check (length(trim(provider_key)) > 0),
    constraint asset_telematics_webhook_event_id_not_blank check (length(trim(provider_event_id)) > 0),
    constraint asset_telematics_webhook_event_type_check check (
        event_type in (
            'provider_ping',
            'location',
            'odometer',
            'reefer_reading',
            'alarm',
            'device_health'
        )
    ),
    constraint asset_telematics_webhook_signature_or_secret_check check (
        signature_validated or shared_secret_validated
    ),
    constraint asset_telematics_webhook_coordinates_valid check (
        (latitude is null or (latitude >= -90 and latitude <= 90))
        and (longitude is null or (longitude >= -180 and longitude <= 180))
    ),
    constraint asset_telematics_webhook_meter_values_valid check (
        (odometer_miles is null or odometer_miles >= 0)
        and (engine_hours is null or engine_hours >= 0)
    ),
    constraint asset_telematics_webhook_alarm_severity_check check (
        alarm_severity is null
        or alarm_severity in ('info', 'warning', 'critical')
    ),
    constraint asset_telematics_webhook_device_health_check check (
        device_health is null
        or device_health in ('healthy', 'degraded', 'failed', 'offline', 'stale', 'unknown')
    )
);

create unique index if not exists asset_telematics_webhook_company_provider_event_uidx
    on asset_telematics_webhook_events(company_name, provider_key, provider_event_id);

create index if not exists asset_telematics_webhook_company_received_idx
    on asset_telematics_webhook_events(company_name, received_at desc, id);

create index if not exists asset_telematics_webhook_asset_received_idx
    on asset_telematics_webhook_events(company_name, asset_id, received_at desc)
    where asset_id is not null;

create index if not exists asset_telematics_webhook_device_received_idx
    on asset_telematics_webhook_events(company_name, provider_key, device_id, received_at desc)
    where device_id is not null;
