-- Asset location history backing GET/POST /api/assets/:id/location-history.

create table if not exists asset_location_history (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    location_timestamp timestamptz not null,
    source text not null,
    confidence text not null default 'unknown',
    city text not null,
    state text not null,
    latitude double precision,
    longitude double precision,
    related_load_id text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_location_history_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_location_history_city_not_blank check (length(trim(city)) > 0 and length(city) <= 120),
    constraint asset_location_history_state_not_blank check (length(trim(state)) > 0 and length(state) <= 40),
    constraint asset_location_history_source_check check (
        source in ('manual', 'gps', 'telematics', 'eld', 'import', 'provider', 'estimated')
    ),
    constraint asset_location_history_confidence_check check (
        confidence in ('gps', 'telematics', 'eld', 'manual', 'estimated', 'unknown')
    ),
    constraint asset_location_history_coordinates_valid check (
        (latitude is null or (latitude >= -90 and latitude <= 90))
        and (longitude is null or (longitude >= -180 and longitude <= 180))
    ),
    constraint asset_location_history_related_load_safe check (
        related_load_id is null or length(trim(related_load_id)) between 1 and 80
    )
);

create index if not exists asset_location_history_company_asset_time_idx
    on asset_location_history(company_name, asset_id, location_timestamp desc, created_at desc);

create index if not exists asset_location_history_company_load_idx
    on asset_location_history(company_name, related_load_id, location_timestamp desc)
    where related_load_id is not null;

create index if not exists asset_location_history_company_source_idx
    on asset_location_history(company_name, source, confidence, location_timestamp desc);
