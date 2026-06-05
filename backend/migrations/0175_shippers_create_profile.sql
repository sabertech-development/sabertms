create table if not exists shippers (
    id uuid primary key,
    company_name text not null,
    name text not null,
    legal_name text,
    dba_name text,
    status text not null,
    status_reason text,
    shipper_type text not null,
    owner text not null,
    primary_contact text not null,
    primary_pickup_location text,
    approved_pending_setup boolean not null default false,
    linked_customer text,
    linked_customers text,
    default_pickup_locations text,
    after_hours_contact text,
    contacts text,
    locations text,
    pickup_instructions text,
    driver_facing_instructions text,
    notes text,
    internal_notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint shippers_pickup_or_pending_setup_chk
        check (
            nullif(trim(coalesce(primary_pickup_location, '')), '') is not null
            or approved_pending_setup = true
        ),
    constraint shippers_status_chk
        check (status in ('active', 'inactive', 'blocked', 'onboarding', 'needs_review', 'archived', 'restored')),
    constraint shippers_status_reason_chk
        check (
            status not in ('blocked', 'needs_review', 'archived')
            or nullif(trim(coalesce(status_reason, '')), '') is not null
        ),
    constraint shippers_type_chk
        check (shipper_type in (
            'customer_shipper',
            'third_party_shipper',
            'warehouse',
            'manufacturer',
            'distributor',
            'port_terminal_shipper',
            'cross_dock_shipper',
            'other'
        ))
);

create unique index if not exists shippers_company_lower_name_uidx
    on shippers(company_name, lower(trim(name)));

create index if not exists shippers_company_status_idx
    on shippers(company_name, status);

create index if not exists shippers_company_type_idx
    on shippers(company_name, shipper_type);

create index if not exists shippers_company_owner_idx
    on shippers(company_name, owner);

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
