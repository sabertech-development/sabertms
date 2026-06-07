-- Location database table foundation hardening.
--
-- This migration is intentionally additive and idempotent. Earlier migrations
-- introduced Location storage incrementally; this pass normalizes the full
-- Location workspace surface, ensures company scope on every Location-owned
-- table, adds missing durable tables for geofence events, notes, and audit
-- evidence, and uses safe NOT VALID foreign keys where legacy data may exist.

create table if not exists locations (
    id uuid primary key,
    company_name text not null,
    name text not null,
    location_type text,
    status text not null default 'active',
    status_reason text,
    address text,
    original_address text,
    normalized_address text,
    address_validation_state text,
    address_correction_required boolean not null default false,
    address_correction_route text,
    address_validation_errors text[] not null default '{}',
    city text,
    state text,
    postal_code text,
    country text not null default 'US',
    timezone text,
    timezone_source text,
    timezone_state text,
    timezone_required boolean not null default true,
    timezone_override_reason text,
    latitude double precision,
    longitude double precision,
    geocode_confidence double precision,
    geocode_source text,
    geocoded_at timestamptz,
    geocode_state text,
    geocode_required boolean not null default true,
    geofence_radius_meters integer,
    geofence_enabled boolean not null default false,
    geofence_source text,
    geofence_confidence double precision,
    primary_contact text,
    after_hours_contact text,
    dispatch_instructions text,
    restricted_instructions text,
    owner text,
    linked_customer_ids uuid[] not null default '{}',
    linked_carrier_ids uuid[] not null default '{}',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table locations
    add column if not exists company_name text,
    add column if not exists location_type text,
    add column if not exists status text not null default 'active',
    add column if not exists status_reason text,
    add column if not exists address text,
    add column if not exists original_address text,
    add column if not exists normalized_address text,
    add column if not exists address_validation_state text,
    add column if not exists address_correction_required boolean not null default false,
    add column if not exists address_correction_route text,
    add column if not exists address_validation_errors text[] not null default '{}',
    add column if not exists timezone text,
    add column if not exists timezone_source text,
    add column if not exists timezone_state text,
    add column if not exists timezone_required boolean not null default true,
    add column if not exists timezone_override_reason text,
    add column if not exists latitude double precision,
    add column if not exists longitude double precision,
    add column if not exists geocode_confidence double precision,
    add column if not exists geocode_source text,
    add column if not exists geocoded_at timestamptz,
    add column if not exists geocode_state text,
    add column if not exists geocode_required boolean not null default true,
    add column if not exists geofence_radius_meters integer,
    add column if not exists geofence_enabled boolean not null default false,
    add column if not exists geofence_source text,
    add column if not exists geofence_confidence double precision,
    add column if not exists primary_contact text,
    add column if not exists after_hours_contact text,
    add column if not exists dispatch_instructions text,
    add column if not exists restricted_instructions text,
    add column if not exists owner text,
    add column if not exists linked_customer_ids uuid[] not null default '{}',
    add column if not exists linked_carrier_ids uuid[] not null default '{}';

update locations
set company_name = 'default'
where company_name is null;

alter table locations
    alter column company_name set not null,
    alter column country set default 'US',
    alter column status set default 'active';

update locations
set linked_customer_ids = '{}'
where linked_customer_ids is null;

update locations
set linked_carrier_ids = '{}'
where linked_carrier_ids is null;

update locations
set address_validation_errors = '{}'
where address_validation_errors is null;

alter table locations
    alter column linked_customer_ids set default '{}',
    alter column linked_customer_ids set not null,
    alter column linked_carrier_ids set default '{}',
    alter column linked_carrier_ids set not null,
    alter column address_validation_errors set default '{}',
    alter column address_validation_errors set not null;

create unique index if not exists locations_company_id_uidx
    on locations (company_name, id);

create index if not exists locations_company_name_search_idx
    on locations (company_name, lower(name), id);

create index if not exists locations_company_status_type_idx
    on locations (company_name, status, location_type, updated_at desc, id);

create index if not exists locations_company_geo_state_idx
    on locations (company_name, geocode_state, geofence_enabled, updated_at desc, id);

create index if not exists locations_company_linked_customer_ids_gin
    on locations using gin (linked_customer_ids);

create index if not exists locations_company_linked_carrier_ids_gin
    on locations using gin (linked_carrier_ids);

create table if not exists contacts (
    id uuid primary key,
    company_name text not null,
    entity_type text not null,
    entity_id uuid,
    name text not null,
    email text,
    phone text,
    role text,
    preferred_communication_method text,
    active boolean not null default true,
    do_not_contact boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table contacts
    add column if not exists company_name text,
    add column if not exists preferred_communication_method text,
    add column if not exists active boolean not null default true,
    add column if not exists do_not_contact boolean not null default false;

update contacts
set company_name = 'default'
where company_name is null;

alter table contacts
    alter column company_name set not null;

create unique index if not exists contacts_company_id_uidx
    on contacts (company_name, id);

create index if not exists contacts_company_location_idx
    on contacts (company_name, entity_id, active, updated_at desc, id)
    where entity_type = 'location';

create index if not exists contacts_company_location_role_idx
    on contacts (company_name, lower(role), active, updated_at desc, id)
    where entity_type = 'location' and role is not null;

create table if not exists location_hours (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    timezone text,
    standard_business_hours text not null default '{}',
    shipping_hours text not null default '{}',
    receiving_hours text not null default '{}',
    appointment_hours text not null default '{}',
    guard_shack_hours text not null default '{}',
    lunch_windows text not null default '[]',
    weekends text not null default '{}',
    holidays text not null default '[]',
    blackout_dates text not null default '[]',
    temporary_closures text not null default '[]',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_hours
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists timezone text,
    add column if not exists standard_business_hours text not null default '{}',
    add column if not exists shipping_hours text not null default '{}',
    add column if not exists receiving_hours text not null default '{}',
    add column if not exists appointment_hours text not null default '{}',
    add column if not exists guard_shack_hours text not null default '{}',
    add column if not exists lunch_windows text not null default '[]',
    add column if not exists weekends text not null default '{}',
    add column if not exists holidays text not null default '[]',
    add column if not exists blackout_dates text not null default '[]',
    add column if not exists temporary_closures text not null default '[]';

create table if not exists location_calendars (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    timezone text,
    holidays text not null default '[]',
    temporary_closures text not null default '[]',
    blackout_dates text not null default '[]',
    special_operating_windows text not null default '[]',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_calendars
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists timezone text,
    add column if not exists holidays text not null default '[]',
    add column if not exists temporary_closures text not null default '[]',
    add column if not exists blackout_dates text not null default '[]',
    add column if not exists special_operating_windows text not null default '[]';

create table if not exists location_appointment_rules (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    appointment_required boolean not null default false,
    fcfs_allowed boolean not null default false,
    appointment_method text,
    scheduling_lead_time_hours integer,
    reschedule_rules text not null default '{}',
    late_arrival_rules text not null default '{}',
    cutoff_times text not null default '{}',
    check_in_requirements text not null default '{}',
    confirmation_number_required boolean not null default false,
    appointment_contact_id uuid,
    appointment_contact text,
    scheduling_portal_url text,
    credentials_reference text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_appointment_rules
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists appointment_required boolean not null default false,
    add column if not exists fcfs_allowed boolean not null default false,
    add column if not exists appointment_method text,
    add column if not exists scheduling_lead_time_hours integer,
    add column if not exists reschedule_rules text not null default '{}',
    add column if not exists late_arrival_rules text not null default '{}',
    add column if not exists cutoff_times text not null default '{}',
    add column if not exists check_in_requirements text not null default '{}',
    add column if not exists confirmation_number_required boolean not null default false,
    add column if not exists appointment_contact_id uuid,
    add column if not exists appointment_contact text,
    add column if not exists scheduling_portal_url text,
    add column if not exists credentials_reference text;

create table if not exists location_access_rules (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    dock_count integer,
    dock_hours text not null default '{}',
    trailer_drop_allowed boolean not null default false,
    overnight_parking_allowed boolean not null default false,
    driver_restroom_available boolean not null default false,
    lumper_required boolean not null default false,
    scale_on_site boolean not null default false,
    pallet_exchange_required boolean not null default false,
    load_locks_required boolean not null default false,
    straps_required boolean not null default false,
    ppe_required boolean not null default false,
    ppe_requirements text,
    truck_route_notes text,
    hazmat_restrictions text,
    reefer_plugin_available boolean not null default false,
    reefer_plugin_instructions text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_access_rules
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists dock_count integer,
    add column if not exists dock_hours text not null default '{}',
    add column if not exists trailer_drop_allowed boolean not null default false,
    add column if not exists overnight_parking_allowed boolean not null default false,
    add column if not exists driver_restroom_available boolean not null default false,
    add column if not exists lumper_required boolean not null default false,
    add column if not exists scale_on_site boolean not null default false,
    add column if not exists pallet_exchange_required boolean not null default false,
    add column if not exists load_locks_required boolean not null default false,
    add column if not exists straps_required boolean not null default false,
    add column if not exists ppe_required boolean not null default false,
    add column if not exists ppe_requirements text,
    add column if not exists truck_route_notes text,
    add column if not exists hazmat_restrictions text,
    add column if not exists reefer_plugin_available boolean not null default false,
    add column if not exists reefer_plugin_instructions text;

create table if not exists location_geofences (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    center_latitude double precision,
    center_longitude double precision,
    radius_meters integer,
    confidence double precision,
    enabled boolean not null default false,
    source text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_geofences_latitude_check
        check (center_latitude is null or center_latitude between -90 and 90),
    constraint location_geofences_longitude_check
        check (center_longitude is null or center_longitude between -180 and 180),
    constraint location_geofences_radius_check
        check (radius_meters is null or radius_meters between 50 and 10000),
    constraint location_geofences_confidence_check
        check (confidence is null or confidence between 0 and 1)
);

create table if not exists location_geofence_events (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    geofence_id uuid,
    event_type text not null,
    source text not null default 'manual',
    occurred_at timestamptz not null default now(),
    load_id uuid,
    asset_id uuid,
    latitude double precision,
    longitude double precision,
    distance_meters integer,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint location_geofence_events_type_check
        check (event_type in ('enter', 'exit', 'dwell_start', 'dwell_end', 'manual_check', 'system_check')),
    constraint location_geofence_events_latitude_check
        check (latitude is null or latitude between -90 and 90),
    constraint location_geofence_events_longitude_check
        check (longitude is null or longitude between -180 and 180),
    constraint location_geofence_events_distance_check
        check (distance_meters is null or distance_meters >= 0),
    constraint location_geofence_events_metadata_object_check
        check (jsonb_typeof(metadata) = 'object')
);

create table if not exists location_customer_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    customer_id uuid not null,
    relationship_type text not null default 'facility',
    active boolean not null default true,
    appointment_rules jsonb not null default '{}'::jsonb,
    access_rules jsonb not null default '{}'::jsonb,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_customer_links
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists customer_id uuid,
    add column if not exists relationship_type text not null default 'facility',
    add column if not exists active boolean not null default true,
    add column if not exists appointment_rules jsonb not null default '{}'::jsonb,
    add column if not exists access_rules jsonb not null default '{}'::jsonb,
    add column if not exists notes text,
    add column if not exists created_by uuid,
    add column if not exists updated_by uuid;

create table if not exists location_carrier_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    carrier_id uuid not null,
    relationship_type text not null default 'terminal',
    active boolean not null default true,
    terminal_rules jsonb not null default '{}'::jsonb,
    yard_rules jsonb not null default '{}'::jsonb,
    shop_rules jsonb not null default '{}'::jsonb,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_carrier_links
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists carrier_id uuid,
    add column if not exists relationship_type text not null default 'terminal',
    add column if not exists active boolean not null default true,
    add column if not exists terminal_rules jsonb not null default '{}'::jsonb,
    add column if not exists yard_rules jsonb not null default '{}'::jsonb,
    add column if not exists shop_rules jsonb not null default '{}'::jsonb,
    add column if not exists notes text,
    add column if not exists created_by uuid,
    add column if not exists updated_by uuid;

create table if not exists location_document_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    document_id uuid not null,
    location_document_type text not null default 'facility_instructions',
    notes text,
    linked_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table location_document_links
    add column if not exists company_name text,
    add column if not exists location_id uuid,
    add column if not exists document_id uuid,
    add column if not exists location_document_type text not null default 'facility_instructions',
    add column if not exists notes text,
    add column if not exists linked_by_user_id uuid;

create table if not exists location_notes (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    author_user_id uuid,
    author_email text,
    note_type text not null default 'internal',
    visibility text not null default 'internal',
    body text not null,
    sensitive boolean not null default false,
    task_id uuid,
    load_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_notes_type_check
        check (note_type in ('internal', 'operations', 'driver', 'appointment', 'access', 'risk', 'system')),
    constraint location_notes_visibility_check
        check (visibility in ('internal', 'dispatch', 'driver', 'customer', 'carrier')),
    constraint location_notes_body_check
        check (length(btrim(body)) > 0)
);

create table if not exists location_audit_events (
    id uuid primary key,
    company_name text not null,
    location_id uuid,
    actor_user_id uuid,
    actor_email text,
    event_type text not null,
    operation text not null,
    route text,
    result_type text,
    result_id text,
    correlation_id text,
    idempotency_key text,
    before_state jsonb,
    after_state jsonb,
    changed_fields text[] not null default '{}',
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint location_audit_events_metadata_object_check
        check (jsonb_typeof(metadata) = 'object')
);

create unique index if not exists location_hours_company_location_uidx
    on location_hours (company_name, location_id);

create unique index if not exists location_calendars_company_location_uidx
    on location_calendars (company_name, location_id);

create unique index if not exists location_appointment_rules_company_location_idx
    on location_appointment_rules (company_name, location_id);

create unique index if not exists location_access_rules_company_location_idx
    on location_access_rules (company_name, location_id);

create unique index if not exists location_geofences_company_location_uidx
    on location_geofences (company_name, location_id);

create unique index if not exists location_customer_links_unique_idx
    on location_customer_links (company_name, location_id, customer_id);

create unique index if not exists location_carrier_links_unique_idx
    on location_carrier_links (company_name, location_id, carrier_id);

create unique index if not exists location_document_links_unique_idx
    on location_document_links (company_name, location_id, document_id);

create index if not exists location_geofence_events_company_location_idx
    on location_geofence_events (company_name, location_id, occurred_at desc, id);

create index if not exists location_notes_company_location_idx
    on location_notes (company_name, location_id, created_at desc, id);

create index if not exists location_notes_company_type_idx
    on location_notes (company_name, note_type, visibility, created_at desc, id);

create index if not exists location_audit_events_company_location_idx
    on location_audit_events (company_name, location_id, created_at desc, id);

create index if not exists location_audit_events_company_operation_idx
    on location_audit_events (company_name, operation, created_at desc, id);

create index if not exists location_audit_events_correlation_idx
    on location_audit_events (company_name, correlation_id)
    where correlation_id is not null;

do $$
declare
    table_name text;
begin
    foreach table_name in array array[
        'location_hours',
        'location_calendars',
        'location_appointment_rules',
        'location_access_rules',
        'location_customer_links',
        'location_carrier_links',
        'location_document_links'
    ]
    loop
        execute format(
            'update %I set company_name = locations.company_name from locations where %I.company_name is null and %I.location_id = locations.id',
            table_name,
            table_name,
            table_name
        );
        execute format(
            'update %I set company_name = ''default'' where company_name is null',
            table_name
        );
        execute format(
            'alter table %I alter column company_name set not null',
            table_name
        );
    end loop;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_hours_location_company_fk'
    ) then
        alter table location_hours
            add constraint location_hours_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_calendars_location_company_fk'
    ) then
        alter table location_calendars
            add constraint location_calendars_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_appointment_rules_location_company_fk'
    ) then
        alter table location_appointment_rules
            add constraint location_appointment_rules_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_access_rules_location_company_fk'
    ) then
        alter table location_access_rules
            add constraint location_access_rules_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_geofences_location_company_fk'
    ) then
        alter table location_geofences
            add constraint location_geofences_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_geofence_events_location_company_fk'
    ) then
        alter table location_geofence_events
            add constraint location_geofence_events_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_geofence_events_geofence_fk'
    ) then
        alter table location_geofence_events
            add constraint location_geofence_events_geofence_fk
            foreign key (geofence_id) references location_geofences(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_customer_links_location_company_fk'
    ) then
        alter table location_customer_links
            add constraint location_customer_links_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_customer_links_customer_fk'
    ) then
        alter table location_customer_links
            add constraint location_customer_links_customer_fk
            foreign key (customer_id) references customers(id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_carrier_links_location_company_fk'
    ) then
        alter table location_carrier_links
            add constraint location_carrier_links_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_carrier_links_carrier_fk'
    ) then
        alter table location_carrier_links
            add constraint location_carrier_links_carrier_fk
            foreign key (carrier_id) references carriers(id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_document_links_location_company_fk'
    ) then
        alter table location_document_links
            add constraint location_document_links_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_document_links_document_fk'
    ) then
        alter table location_document_links
            add constraint location_document_links_document_fk
            foreign key (document_id) references documents(id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_document_links_linked_by_user_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'users'
    ) then
        alter table location_document_links
            add constraint location_document_links_linked_by_user_fk
            foreign key (linked_by_user_id) references users(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_notes_location_company_fk'
    ) then
        alter table location_notes
            add constraint location_notes_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            on delete cascade not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_notes_author_user_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'users'
    ) then
        alter table location_notes
            add constraint location_notes_author_user_fk
            foreign key (author_user_id) references users(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_notes_task_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'tasks'
    ) then
        alter table location_notes
            add constraint location_notes_task_fk
            foreign key (task_id) references tasks(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_notes_load_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'loads'
    ) then
        alter table location_notes
            add constraint location_notes_load_fk
            foreign key (load_id) references loads(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_audit_events_location_company_fk'
    ) then
        alter table location_audit_events
            add constraint location_audit_events_location_company_fk
            foreign key (company_name, location_id) references locations(company_name, id)
            not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_audit_events_actor_user_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'users'
    ) then
        alter table location_audit_events
            add constraint location_audit_events_actor_user_fk
            foreign key (actor_user_id) references users(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_geofence_events_load_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'loads'
    ) then
        alter table location_geofence_events
            add constraint location_geofence_events_load_fk
            foreign key (load_id) references loads(id)
            on delete set null not valid;
    end if;
end $$;

do $$
begin
    if not exists (
        select 1 from pg_constraint where conname = 'location_geofence_events_asset_fk'
    )
    and exists (
        select 1 from information_schema.tables
        where table_schema = current_schema()
          and table_name = 'assets'
    ) then
        alter table location_geofence_events
            add constraint location_geofence_events_asset_fk
            foreign key (asset_id) references assets(id)
            on delete set null not valid;
    end if;
end $$;

-- Rollback notes:
-- 1. This migration is additive. For a routine rollback, first export durable audit and note evidence,
--    then drop location_audit_events, location_notes,
--    location_geofence_events, and location_geofences if no later migration uses
--    them.
-- 2. Do not drop shared locations or contacts during routine rollback; they are
--    long-lived network tables. If rollback must remove only this hardening
--    pass, drop the indexes and explicit *_company_fk constraints added above
--    while preserving company_name columns for tenant isolation.
-- 3. Existing Location feature tables can remain in place on rollback. They are
--    already used by earlier migrations and routes; removing them requires a
--    data export and a coordinated application rollback.
-- 4. Foreign keys are created as NOT VALID to avoid blocking rollout on legacy
--    rows. Validate them after tenant cleanup with ALTER TABLE ... VALIDATE
--    CONSTRAINT during a controlled maintenance window.
--    Rollback operators must validate them after tenant cleanup before enabling
--    stricter dependent Location workflows.
