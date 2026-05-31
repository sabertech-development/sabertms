create table if not exists tracking_geofence_configurations (
    geofence_id uuid primary key default gen_random_uuid(),
    company_name text not null,
    location_id uuid,
    facility_name text not null,
    geofence_type text not null,
    latitude double precision not null,
    longitude double precision not null,
    radius_meters integer not null,
    active boolean not null default true,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    check (geofence_type in ('pickup', 'delivery', 'yard', 'cross_dock', 'customer', 'carrier_terminal', 'other')),
    check (latitude >= -90 and latitude <= 90),
    check (longitude >= -180 and longitude <= 180),
    check (radius_meters >= 50 and radius_meters <= 10000),
    unique(company_name, facility_name, geofence_type)
);

create index if not exists tracking_geofence_configurations_company_type_idx
    on tracking_geofence_configurations(company_name, geofence_type, active, updated_at desc);

create index if not exists tracking_geofence_configurations_company_location_idx
    on tracking_geofence_configurations(company_name, location_id, active)
    where location_id is not null;
