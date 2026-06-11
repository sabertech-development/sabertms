-- Asset geofence event tracking for yard, customer facility, and shop transitions.

create table if not exists asset_geofence_events (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    event_type text not null,
    facility_type text not null,
    facility_id text,
    facility_name text not null,
    event_timestamp timestamptz not null,
    source text not null default 'telematics',
    latitude double precision,
    longitude double precision,
    related_assignment_id uuid,
    related_load_id text,
    availability_status text,
    tracking_event_id text,
    duplicate boolean not null default false,
    reason text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    constraint asset_geofence_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_geofence_event_type_check check (
        event_type in (
            'yard_entry',
            'yard_exit',
            'customer_facility_arrival',
            'customer_facility_departure',
            'shop_arrival',
            'shop_departure'
        )
    ),
    constraint asset_geofence_facility_type_check check (
        facility_type in ('yard', 'customer_facility', 'shop')
    ),
    constraint asset_geofence_facility_name_not_blank check (length(trim(facility_name)) > 0),
    constraint asset_geofence_coordinates_valid check (
        (latitude is null or (latitude >= -90 and latitude <= 90))
        and (longitude is null or (longitude >= -180 and longitude <= 180))
    )
);

create unique index if not exists asset_geofence_events_dedupe_uidx
    on asset_geofence_events(
        company_name,
        asset_id,
        event_type,
        coalesce(facility_id, ''),
        event_timestamp
    );

create index if not exists asset_geofence_events_asset_time_idx
    on asset_geofence_events(company_name, asset_id, event_timestamp desc, id);

create index if not exists asset_geofence_events_assignment_idx
    on asset_geofence_events(company_name, related_assignment_id, event_timestamp desc)
    where related_assignment_id is not null;

create index if not exists asset_geofence_events_facility_idx
    on asset_geofence_events(company_name, facility_type, facility_id, event_timestamp desc);
