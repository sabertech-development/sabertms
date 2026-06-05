-- Location geofence route support.
-- Rollback: drop constraints, indexes, and geofence_confidence when no callers depend on it.

alter table locations add column if not exists geofence_confidence double precision;

do $$
begin
    if not exists (
        select 1
        from pg_constraint
        where conname = 'locations_geofence_latitude_check'
    ) then
        alter table locations
            add constraint locations_geofence_latitude_check
            check (latitude is null or (latitude >= -90 and latitude <= 90));
    end if;

    if not exists (
        select 1
        from pg_constraint
        where conname = 'locations_geofence_longitude_check'
    ) then
        alter table locations
            add constraint locations_geofence_longitude_check
            check (longitude is null or (longitude >= -180 and longitude <= 180));
    end if;

    if not exists (
        select 1
        from pg_constraint
        where conname = 'locations_geofence_radius_check'
    ) then
        alter table locations
            add constraint locations_geofence_radius_check
            check (geofence_radius_meters is null or (geofence_radius_meters >= 50 and geofence_radius_meters <= 10000));
    end if;

    if not exists (
        select 1
        from pg_constraint
        where conname = 'locations_geofence_confidence_check'
    ) then
        alter table locations
            add constraint locations_geofence_confidence_check
            check (geofence_confidence is null or (geofence_confidence >= 0 and geofence_confidence <= 1));
    end if;

    if not exists (
        select 1
        from pg_constraint
        where conname = 'locations_enabled_geofence_complete_check'
    ) then
        alter table locations
            add constraint locations_enabled_geofence_complete_check
            check (
                geofence_enabled = false
                or (
                    latitude is not null
                    and longitude is not null
                    and geofence_radius_meters is not null
                    and nullif(btrim(coalesce(geofence_source, '')), '') is not null
                )
            );
    end if;
end $$;

create index if not exists locations_company_geofence_source_idx
    on locations (company_name, geofence_source, updated_at desc)
    where geofence_source is not null;
