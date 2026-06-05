alter table shippers add column if not exists status_reason text;

alter table shippers drop constraint if exists shippers_status_reason_chk;
alter table shippers add constraint shippers_status_reason_chk
    check (
        status not in ('blocked', 'needs_review', 'archived')
        or nullif(trim(coalesce(status_reason, '')), '') is not null
    );

create table if not exists shipper_customer_links (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    customer_id uuid not null references customers(id) on delete cascade,
    customer_name text not null,
    customer_rule_profile text not null,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_customer_links_name_not_blank
        check (nullif(trim(customer_name), '') is not null),
    constraint shipper_customer_links_rule_not_blank
        check (nullif(trim(customer_rule_profile), '') is not null)
);

create unique index if not exists shipper_customer_links_company_shipper_customer_uidx
    on shipper_customer_links(company_name, shipper_id, customer_id);

create index if not exists shipper_customer_links_company_shipper_active_idx
    on shipper_customer_links(company_name, shipper_id, active);

create index if not exists shipper_customer_links_company_customer_active_idx
    on shipper_customer_links(company_name, customer_id, active);

create table if not exists shipper_pickup_locations (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    location_id uuid references locations(id) on delete set null,
    facility_name text not null,
    location_role text not null,
    default_pickup boolean not null default false,
    active boolean not null default true,
    address text,
    yard_spot_instructions text,
    appointment_required boolean not null default false,
    appointment_state text not null default 'not_required',
    geofence_state text not null default 'not_configured',
    data_quality_state text not null default 'complete',
    pickup_instructions text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_pickup_locations_facility_not_blank
        check (nullif(trim(facility_name), '') is not null),
    constraint shipper_pickup_locations_role_chk
        check (location_role in ('default_pickup', 'alternate_pickup', 'yard', 'spot')),
    constraint shipper_pickup_locations_appointment_chk
        check (appointment_state in ('required', 'not_required', 'scheduled', 'pending', 'confirmed', 'not_supported')),
    constraint shipper_pickup_locations_geofence_chk
        check (geofence_state in ('configured', 'not_configured', 'missing', 'needs_review')),
    constraint shipper_pickup_locations_data_quality_chk
        check (data_quality_state in ('complete', 'missing_address', 'missing_geofence', 'needs_review'))
);

create unique index if not exists shipper_pickup_locations_one_default_uidx
    on shipper_pickup_locations(company_name, shipper_id)
    where active and default_pickup;

create index if not exists shipper_pickup_locations_company_shipper_active_idx
    on shipper_pickup_locations(company_name, shipper_id, active, default_pickup);

create index if not exists shipper_pickup_locations_company_location_idx
    on shipper_pickup_locations(company_name, location_id)
    where location_id is not null;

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

create table if not exists shipper_pickup_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    appointment_required boolean not null default false,
    fcfs_allowed boolean not null default false,
    pickup_window_start text,
    pickup_window_end text,
    early_pickup_allowed boolean not null default false,
    late_pickup_handling text,
    reschedule_rule text,
    cutoff_time text,
    check_in_requirements text,
    pickup_number_required boolean not null default false,
    po_reference_required boolean not null default false,
    driver_id_required boolean not null default false,
    seal_required boolean not null default false,
    seal_requirements text,
    scale_required boolean not null default false,
    scale_requirements text,
    lumper_required boolean not null default false,
    lumper_rules text,
    pallet_exchange_required boolean not null default false,
    pallet_rules text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_pickup_rules_late_handling_chk
        check (
            late_pickup_handling is null
            or late_pickup_handling in ('call_ahead', 'reschedule', 'work_in', 'reject', 'after_hours_only')
        ),
    constraint shipper_pickup_rules_reschedule_chk
        check (
            reschedule_rule is null
            or reschedule_rule in ('same_day_allowed', 'next_day_required', 'appointment_team_required', 'customer_approval_required')
        ),
    constraint shipper_pickup_rules_window_start_chk
        check (
            pickup_window_start is null
            or pickup_window_start ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'
        ),
    constraint shipper_pickup_rules_window_end_chk
        check (
            pickup_window_end is null
            or pickup_window_end ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'
        ),
    constraint shipper_pickup_rules_cutoff_chk
        check (
            cutoff_time is null
            or cutoff_time ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'
        ),
    constraint shipper_pickup_rules_window_order_chk
        check (
            pickup_window_start is null
            or pickup_window_end is null
            or pickup_window_start < pickup_window_end
        )
);

create unique index if not exists shipper_pickup_rules_company_shipper_uidx
    on shipper_pickup_rules(company_name, shipper_id);

create table if not exists shipper_appointment_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    appointment_method text,
    appointment_contact text,
    appointment_contact_id uuid,
    scheduling_lead_time_hours integer,
    confirmation_number_required boolean not null default false,
    scheduling_portal_url text,
    credentials_reference text,
    appointment_failure_handling text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_appointment_rules_method_chk
        check (
            appointment_method is null
            or appointment_method in ('phone', 'email', 'portal', 'edi', 'customer_managed', 'shipper_managed', 'not_required')
        ),
    constraint shipper_appointment_rules_lead_time_chk
        check (
            scheduling_lead_time_hours is null
            or scheduling_lead_time_hours between 0 and 720
        ),
    constraint shipper_appointment_rules_portal_url_chk
        check (
            scheduling_portal_url is null
            or scheduling_portal_url ~ '^https?://[^[:space:]]+$'
        ),
    constraint shipper_appointment_rules_failure_chk
        check (
            appointment_failure_handling is null
            or appointment_failure_handling in ('hold_pickup', 'call_shipper', 'escalate_to_customer', 'reschedule', 'mark_setup_blocked')
        ),
    constraint shipper_appointment_rules_credentials_reference_chk
        check (
            credentials_reference is null
            or (
                credentials_reference !~* '(password=|passwd=|token=|api_key=|apikey=|client_secret=|username:|login:)'
                and credentials_reference !~ '[[:space:]]'
            )
        )
);

create unique index if not exists shipper_appointment_rules_company_shipper_uidx
    on shipper_appointment_rules(company_name, shipper_id);

create index if not exists shipper_appointment_rules_company_contact_idx
    on shipper_appointment_rules(company_name, appointment_contact_id)
    where appointment_contact_id is not null;

create table if not exists shipper_access_rules (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null references shippers(id) on delete cascade,
    dock_count integer,
    dock_hours text,
    trailer_drop_allowed boolean not null default false,
    overnight_parking_allowed boolean not null default false,
    ppe_required boolean not null default false,
    ppe_requirements text,
    gate_security_instructions text,
    truck_entrance text,
    no_idling_rules text,
    hazmat_restrictions text,
    reefer_plugin_available boolean not null default false,
    reefer_plugin_instructions text,
    load_securement_requirements text,
    driver_amenities text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shipper_access_rules_dock_count_chk
        check (dock_count is null or dock_count between 0 and 999)
);

create unique index if not exists shipper_access_rules_company_shipper_uidx
    on shipper_access_rules(company_name, shipper_id);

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
