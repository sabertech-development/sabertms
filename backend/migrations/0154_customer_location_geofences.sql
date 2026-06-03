alter table locations add column if not exists latitude double precision;
alter table locations add column if not exists longitude double precision;
alter table locations add column if not exists geofence_radius_meters integer;
alter table locations add column if not exists geofence_enabled boolean not null default false;
alter table locations add column if not exists geofence_source text;

create index if not exists locations_company_geofence_enabled_idx
    on locations (company_name, geofence_enabled)
    where geofence_enabled = true;

create index if not exists locations_company_customer_geofence_idx
    on locations (company_name, customer_location_type, geofence_enabled)
    where geofence_enabled = true;
