-- Forward-only shipper operational extensions moved out of already-applied migration 0198.
-- Do not edit historical migration checksums; append new shipper schema here.

create table if not exists shipper_geofence_profiles (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    pickup_location_id uuid not null references shipper_pickup_locations(id) on delete cascade,
    tracking_geofence_id uuid,
    geofence_state text not null default 'not_configured',
    geofence_confidence double precision,
    use_for_arrival boolean not null default true,
    use_for_departure boolean not null default true,
    use_for_detention boolean not null default true,
    manual_override boolean not null default false,
    override_reason text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_geofence_profiles_state_chk
        check (geofence_state in ('configured', 'not_configured', 'missing', 'needs_review')),
    constraint shipper_geofence_profiles_confidence_chk
        check (geofence_confidence is null or (geofence_confidence >= 0 and geofence_confidence <= 1)),
    constraint shipper_geofence_profiles_override_reason_chk
        check (manual_override = false or nullif(trim(coalesce(override_reason, '')), '') is not null)
);

create index if not exists shipper_geofence_profiles_company_shipper_idx
    on shipper_geofence_profiles(company_name, shipper_id, geofence_state, updated_at desc);

create unique index if not exists shipper_geofence_profiles_company_pickup_uidx
    on shipper_geofence_profiles(company_name, shipper_id, pickup_location_id);

create index if not exists shipper_geofence_profiles_tracking_idx
    on shipper_geofence_profiles(company_name, tracking_geofence_id)
    where tracking_geofence_id is not null;

create table if not exists shipper_check_ins (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    pickup_location_id uuid references shipper_pickup_locations(id) on delete set null,
    load_id uuid,
    appointment_id uuid,
    tracking_event_id uuid references load_events(id) on delete set null,
    detention_event_id uuid references load_detention_events(detention_id) on delete set null,
    check_in_at timestamptz not null,
    check_out_at timestamptz,
    driver_name text not null,
    driver_phone text,
    tractor_number text,
    trailer_number text,
    guard_shack_status text not null default 'checked_in',
    dock_assignment text,
    exception_state text not null default 'none',
    exception_notes text,
    manual_correction boolean not null default false,
    correction_reason text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_check_ins_driver_name_present_chk
        check (nullif(trim(driver_name), '') is not null),
    constraint shipper_check_ins_guard_status_chk
        check (guard_shack_status in ('pending', 'checked_in', 'cleared', 'held', 'rejected', 'checked_out')),
    constraint shipper_check_ins_exception_state_chk
        check (exception_state in ('none', 'guard_hold', 'dock_delay', 'missing_appointment', 'driver_issue', 'load_issue', 'other')),
    constraint shipper_check_ins_time_window_chk
        check (check_out_at is null or check_out_at >= check_in_at),
    constraint shipper_check_ins_manual_correction_reason_chk
        check (manual_correction = false or nullif(trim(coalesce(correction_reason, '')), '') is not null)
);

create index if not exists shipper_check_ins_company_shipper_idx
    on shipper_check_ins(company_name, shipper_id, check_in_at desc);

create index if not exists shipper_check_ins_company_load_idx
    on shipper_check_ins(company_name, load_id, check_in_at desc)
    where load_id is not null;

create index if not exists shipper_check_ins_open_idx
    on shipper_check_ins(company_name, shipper_id, check_in_at desc)
    where check_out_at is null;


create table if not exists shipper_restricted_facility_instructions (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    gate_code text,
    security_instructions text,
    restricted_routing_notes text,
    sensitive_dock_instructions text,
    last_update_reason text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_restricted_instructions_reason_not_blank
        check (nullif(trim(last_update_reason), '') is not null)
);

create unique index if not exists shipper_restricted_instructions_company_shipper_uidx
    on shipper_restricted_facility_instructions(company_name, shipper_id);

create table if not exists shipper_commodity_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    common_commodities text,
    restricted_commodities text,
    hazmat_state text,
    temperature_min_f integer,
    temperature_max_f integer,
    temperature_requirements text,
    packaging_type text,
    pallet_exchange_required boolean not null default false,
    pallet_exchange_rules text,
    high_value_freight boolean not null default false,
    high_value_rules text,
    food_grade_required boolean not null default false,
    food_grade_requirements text,
    seal_required boolean not null default false,
    seal_rules text,
    weight_verification_required boolean not null default false,
    weight_verification_rules text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_commodity_rules_hazmat_state_chk
        check (
            hazmat_state is null
            or hazmat_state in ('none', 'allowed', 'restricted', 'prohibited', 'requires_review')
        ),
    constraint shipper_commodity_rules_packaging_type_chk
        check (
            packaging_type is null
            or packaging_type in ('palletized', 'floor_loaded', 'slip_sheet', 'crate', 'drum', 'tote', 'roll', 'loose', 'mixed', 'custom')
        ),
    constraint shipper_commodity_rules_temperature_range_chk
        check (
            temperature_min_f is null
            or temperature_max_f is null
            or temperature_min_f <= temperature_max_f
        )
);

create unique index if not exists shipper_commodity_rules_company_shipper_uidx
    on shipper_commodity_rules(company_name, shipper_id);

create table if not exists shipper_packaging_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    primary_packaging_type text,
    palletized_profile text,
    floor_loaded_profile text,
    slip_sheet_profile text,
    crate_profile text,
    drum_profile text,
    tote_profile text,
    roll_profile text,
    loose_profile text,
    custom_packaging_profile text,
    equipment_requirements text,
    document_requirements text,
    new_load_conflict_rules text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_packaging_rules_primary_type_chk
        check (
            primary_packaging_type is null
            or primary_packaging_type in ('palletized', 'floor_loaded', 'slip_sheet', 'crate', 'drum', 'tote', 'roll', 'loose', 'custom')
        )
);

create unique index if not exists shipper_packaging_rules_company_shipper_uidx
    on shipper_packaging_rules(company_name, shipper_id);

create table if not exists shipper_document_requirements (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    pickup_bol_required boolean not null default false,
    packing_list_required boolean not null default false,
    po_required boolean not null default false,
    pickup_confirmation_required boolean not null default false,
    scale_ticket_required boolean not null default false,
    temperature_log_required boolean not null default false,
    seal_record_required boolean not null default false,
    hazmat_papers_required boolean not null default false,
    custom_shipper_documents text,
    load_link_rules text,
    document_link_rules text,
    closeout_blocking boolean not null default false,
    billing_blocking boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists shipper_document_requirements_company_shipper_uidx
    on shipper_document_requirements(company_name, shipper_id);

alter table document_links
    drop constraint if exists document_links_record_type_check;

alter table document_links
    add constraint document_links_record_type_check check (
        linked_record_type in (
            'load',
            'carrier',
            'customer',
            'shipper',
            'task',
            'invoice',
            'claim',
            'tracking_event'
        )
    );

create table if not exists shipper_document_links (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    shipper_document_type text not null default 'facility_instructions',
    notes text,
    linked_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_document_links_type_check
        check (
            shipper_document_type in (
                'facility_instructions',
                'routing_guide',
                'security_procedure',
                'dock_map',
                'appointment_instructions',
                'photo',
                'permit',
                'custom'
            )
        )
);

create unique index if not exists shipper_document_links_unique_idx
    on shipper_document_links(company_name, shipper_id, document_id);

create index if not exists shipper_document_links_shipper_idx
    on shipper_document_links(company_name, shipper_id, shipper_document_type, updated_at desc);

create index if not exists shipper_document_links_document_idx
    on shipper_document_links(company_name, document_id, updated_at desc);

create table if not exists shipper_load_defaults (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    default_origin text,
    default_customer text,
    default_customer_id uuid,
    default_commodity text,
    default_equipment text,
    default_mode text,
    pickup_contact text,
    pickup_contact_id uuid,
    pickup_instructions text,
    required_references text,
    required_documents text,
    service_rules text,
    customer_update_rules text,
    apply_to_new_load boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_load_defaults_mode_chk
        check (
            default_mode is null
            or default_mode in ('ftl', 'ltl', 'partial', 'intermodal', 'drayage', 'parcel', 'expedited', 'dedicated')
        )
);

create unique index if not exists shipper_load_defaults_company_shipper_uidx
    on shipper_load_defaults(company_name, shipper_id);

create index if not exists shipper_load_defaults_company_customer_idx
    on shipper_load_defaults(company_name, default_customer_id)
    where default_customer_id is not null;

create table if not exists shipper_required_reference_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    reference_name text not null,
    reference_key text not null,
    validation_pattern text,
    min_length integer,
    max_length integer,
    unique_per_load boolean not null default false,
    effective_from date,
    effective_until date,
    applies_to_new_load boolean not null default true,
    applies_to_tender_intake boolean not null default true,
    operator_error text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_required_reference_rules_key_present_chk
        check (length(trim(reference_key)) > 0),
    constraint shipper_required_reference_rules_length_chk
        check (
            (min_length is null or min_length >= 0)
            and (max_length is null or max_length >= 0)
            and (min_length is null or max_length is null or min_length <= max_length)
        ),
    constraint shipper_required_reference_rules_effective_date_chk
        check (effective_from is null or effective_until is null or effective_from <= effective_until)
);

create index if not exists shipper_required_reference_rules_company_shipper_idx
    on shipper_required_reference_rules(company_name, shipper_id, applies_to_new_load, applies_to_tender_intake);

create unique index if not exists shipper_required_reference_rules_company_shipper_key_uidx
    on shipper_required_reference_rules(company_name, shipper_id, reference_key);
