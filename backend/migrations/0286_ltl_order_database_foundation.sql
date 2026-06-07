-- LTL Orders durable database foundation.
-- Rollback: export tenant-scoped LTL order tables and matching ltl_order_audit_events/search_audit_log evidence before dropping these tables.
-- Risk: additive schema only; no existing loadboard or Operations rows are rewritten by this migration.

create table if not exists ltl_orders (
    id uuid primary key,
    company_name text not null,
    order_number text not null,
    load_number text,
    customer_id uuid,
    customer_name text not null,
    shipper_id uuid,
    shipper_name text not null,
    consignee_id uuid,
    consignee_name text not null,
    carrier_id uuid,
    carrier_name text,
    pro_number text,
    bol_number text,
    po_number text,
    origin_name text not null,
    origin_city text,
    origin_state text,
    origin_postal_code text,
    destination_name text not null,
    destination_city text,
    destination_state text,
    destination_postal_code text,
    pickup_at timestamptz,
    delivery_eta_at timestamptz,
    status text not null default 'draft',
    exception_state text not null default 'clear',
    billing_state text not null default 'not_ready',
    total_pieces integer not null default 0,
    total_weight_lbs numeric(12, 2) not null default 0,
    total_pallets integer not null default 0,
    freight_summary text,
    special_instructions text,
    created_by_user_id uuid,
    created_by text,
    updated_by_user_id uuid,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_orders_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_orders_order_number_not_blank check (length(trim(order_number)) > 0),
    constraint ltl_orders_customer_not_blank check (length(trim(customer_name)) > 0),
    constraint ltl_orders_shipper_not_blank check (length(trim(shipper_name)) > 0),
    constraint ltl_orders_consignee_not_blank check (length(trim(consignee_name)) > 0),
    constraint ltl_orders_origin_not_blank check (length(trim(origin_name)) > 0),
    constraint ltl_orders_destination_not_blank check (length(trim(destination_name)) > 0),
    constraint ltl_orders_totals_non_negative check (
        total_pieces >= 0 and total_weight_lbs >= 0 and total_pallets >= 0
    ),
    constraint ltl_orders_status_check check (
        status in (
            'draft',
            'rated',
            'carrier_selected',
            'tendered',
            'booked',
            'pickup_scheduled',
            'picked_up',
            'in_transit',
            'out_for_delivery',
            'delivered',
            'exception',
            'billing_ready',
            'billed',
            'closed',
            'canceled'
        )
    ),
    constraint ltl_orders_exception_state_check check (
        exception_state in ('clear', 'watch', 'blocked', 'exception', 'resolved')
    ),
    constraint ltl_orders_billing_state_check check (
        billing_state in ('not_ready', 'blocked', 'ready', 'handed_off', 'invoiced', 'closed')
    )
);

create unique index if not exists ltl_orders_company_order_number_uidx
    on ltl_orders(company_name, lower(trim(order_number)));

create index if not exists ltl_orders_company_order_number_idx
    on ltl_orders(company_name, order_number);

create index if not exists ltl_orders_company_load_number_idx
    on ltl_orders(company_name, load_number)
    where load_number is not null;

create index if not exists ltl_orders_company_customer_idx
    on ltl_orders(company_name, customer_name, updated_at desc);

create index if not exists ltl_orders_company_shipper_idx
    on ltl_orders(company_name, shipper_name, pickup_at desc);

create index if not exists ltl_orders_company_consignee_idx
    on ltl_orders(company_name, consignee_name, delivery_eta_at desc);

create index if not exists ltl_orders_company_carrier_idx
    on ltl_orders(company_name, carrier_name, updated_at desc)
    where carrier_name is not null;

create index if not exists ltl_orders_company_pro_idx
    on ltl_orders(company_name, pro_number)
    where pro_number is not null;

create index if not exists ltl_orders_company_bol_idx
    on ltl_orders(company_name, bol_number)
    where bol_number is not null;

create index if not exists ltl_orders_company_po_idx
    on ltl_orders(company_name, po_number)
    where po_number is not null;

create index if not exists ltl_orders_company_status_pickup_idx
    on ltl_orders(company_name, status, pickup_at desc, id);

create index if not exists ltl_orders_company_delivery_eta_idx
    on ltl_orders(company_name, delivery_eta_at desc, id)
    where delivery_eta_at is not null;

create index if not exists ltl_orders_company_exception_billing_idx
    on ltl_orders(company_name, exception_state, billing_state, updated_at desc, id);

create index if not exists ltl_orders_company_updated_idx
    on ltl_orders(company_name, updated_at desc, id);

create table if not exists ltl_order_freight_lines (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    line_number integer not null,
    pieces integer not null,
    package_type text not null,
    weight_lbs numeric(12, 2) not null,
    length_in numeric(10, 2),
    width_in numeric(10, 2),
    height_in numeric(10, 2),
    nmfc text,
    freight_class text not null,
    commodity text not null,
    stackable boolean not null default false,
    hazardous boolean not null default false,
    temperature_controlled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_freight_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_freight_line_positive check (line_number > 0 and pieces > 0 and weight_lbs > 0),
    constraint ltl_freight_dimensions_non_negative check (
        coalesce(length_in, 0) >= 0 and coalesce(width_in, 0) >= 0 and coalesce(height_in, 0) >= 0
    ),
    constraint ltl_freight_class_not_blank check (length(trim(freight_class)) > 0),
    constraint ltl_freight_commodity_not_blank check (length(trim(commodity)) > 0)
);

create unique index if not exists ltl_order_freight_lines_company_order_line_uidx
    on ltl_order_freight_lines(company_name, order_id, line_number);

create index if not exists ltl_order_freight_lines_company_order_idx
    on ltl_order_freight_lines(company_name, order_id, line_number);

create index if not exists ltl_order_freight_lines_company_class_idx
    on ltl_order_freight_lines(company_name, freight_class, nmfc);

create table if not exists ltl_order_handling_units (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    freight_line_id uuid references ltl_order_freight_lines(id) on delete set null,
    parent_handling_unit_id uuid references ltl_order_handling_units(id) on delete set null,
    unit_id text not null,
    unit_type text not null,
    piece_count integer not null default 1,
    weight_lbs numeric(12, 2) not null default 0,
    length_in numeric(10, 2),
    width_in numeric(10, 2),
    height_in numeric(10, 2),
    label_ids uuid[] not null default '{}',
    status text not null default 'planned',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_handling_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_handling_unit_id_not_blank check (length(trim(unit_id)) > 0),
    constraint ltl_handling_piece_count_positive check (piece_count > 0),
    constraint ltl_handling_weight_non_negative check (weight_lbs >= 0),
    constraint ltl_handling_status_check check (
        status in ('planned', 'labeled', 'picked_up', 'in_transit', 'delivered', 'voided')
    )
);

create unique index if not exists ltl_order_handling_units_company_order_unit_uidx
    on ltl_order_handling_units(company_name, order_id, lower(trim(unit_id)));

create index if not exists ltl_order_handling_units_company_order_idx
    on ltl_order_handling_units(company_name, order_id, status);

create table if not exists ltl_order_references (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    reference_type text not null,
    reference_value text not null,
    source text not null default 'operator',
    created_at timestamptz not null default now(),
    constraint ltl_reference_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_reference_type_not_blank check (length(trim(reference_type)) > 0),
    constraint ltl_reference_value_not_blank check (length(trim(reference_value)) > 0)
);

create unique index if not exists ltl_order_references_company_order_ref_uidx
    on ltl_order_references(company_name, order_id, lower(trim(reference_type)), lower(trim(reference_value)));

create index if not exists ltl_order_references_company_value_idx
    on ltl_order_references(company_name, reference_value);

create table if not exists ltl_order_accessorials (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    accessorial_code text not null,
    accessorial_label text,
    charge_cents bigint,
    evidence_required boolean not null default false,
    evidence_document_ids uuid[] not null default '{}',
    approval_state text not null default 'not_required',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_accessorial_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_accessorial_code_not_blank check (length(trim(accessorial_code)) > 0),
    constraint ltl_accessorial_charge_non_negative check (charge_cents is null or charge_cents >= 0),
    constraint ltl_accessorial_approval_state_check check (
        approval_state in ('not_required', 'pending', 'approved', 'rejected')
    )
);

create unique index if not exists ltl_order_accessorials_company_order_code_uidx
    on ltl_order_accessorials(company_name, order_id, lower(trim(accessorial_code)));

create index if not exists ltl_order_accessorials_company_order_idx
    on ltl_order_accessorials(company_name, order_id, approval_state);

create table if not exists ltl_order_appointments (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    appointment_type text not null,
    appointment_at timestamptz,
    appointment_window_start timestamptz,
    appointment_window_end timestamptz,
    contact_name text,
    contact_phone text,
    confirmation_number text,
    status text not null default 'requested',
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_appointment_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_appointment_type_check check (
        appointment_type in ('pickup', 'delivery', 'terminal', 'redelivery', 'will_call')
    ),
    constraint ltl_appointment_status_check check (
        status in ('requested', 'scheduled', 'confirmed', 'missed', 'canceled', 'completed')
    ),
    constraint ltl_appointment_window_check check (
        appointment_window_start is null
        or appointment_window_end is null
        or appointment_window_end >= appointment_window_start
    )
);

create index if not exists ltl_order_appointments_company_order_idx
    on ltl_order_appointments(company_name, order_id, appointment_type, status);

create index if not exists ltl_order_appointments_company_due_idx
    on ltl_order_appointments(company_name, appointment_at, status)
    where appointment_at is not null;

create table if not exists ltl_order_rating_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    quote_id text,
    rate_id text,
    rate_state text not null default 'not_requested',
    selected_carrier text,
    selected_service_level text,
    customer_total_cents bigint,
    carrier_cost_cents bigint,
    fuel_surcharge_cents bigint,
    accessorial_total_cents bigint,
    expires_at timestamptz,
    source_responses jsonb not null default '[]'::jsonb,
    blockers jsonb not null default '[]'::jsonb,
    updated_at timestamptz not null default now(),
    constraint ltl_rating_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_rating_state_check check (
        rate_state in ('not_requested', 'requested', 'partial', 'rated', 'expired', 'failed', 'manual_override')
    ),
    constraint ltl_rating_amounts_non_negative check (
        coalesce(customer_total_cents, 0) >= 0
        and coalesce(carrier_cost_cents, 0) >= 0
        and coalesce(fuel_surcharge_cents, 0) >= 0
        and coalesce(accessorial_total_cents, 0) >= 0
    )
);

create unique index if not exists ltl_order_rating_state_company_order_uidx
    on ltl_order_rating_state(company_name, order_id);

create index if not exists ltl_order_rating_state_company_state_idx
    on ltl_order_rating_state(company_name, rate_state, expires_at);

create table if not exists ltl_order_tender_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    tender_id text,
    carrier_id uuid,
    carrier_name text,
    tender_state text not null default 'not_tendered',
    provider text,
    provider_request_id text,
    provider_response_state text,
    sent_at timestamptz,
    accepted_at timestamptz,
    rejected_at timestamptz,
    retry_parent_tender_id text,
    blockers jsonb not null default '[]'::jsonb,
    updated_at timestamptz not null default now(),
    constraint ltl_tender_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_tender_state_check check (
        tender_state in ('not_tendered', 'queued', 'sent', 'accepted', 'rejected', 'failed', 'canceled')
    )
);

create index if not exists ltl_order_tender_state_company_order_idx
    on ltl_order_tender_state(company_name, order_id, tender_state);

create index if not exists ltl_order_tender_state_company_tender_idx
    on ltl_order_tender_state(company_name, tender_id)
    where tender_id is not null;

create table if not exists ltl_order_document_links (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    document_id uuid,
    document_type text not null,
    document_state text not null default 'required',
    file_name text,
    generated boolean not null default false,
    generated_by text,
    generated_at timestamptz,
    version integer not null default 1,
    export_state text not null default 'not_exported',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint ltl_document_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_document_type_not_blank check (length(trim(document_type)) > 0),
    constraint ltl_document_version_positive check (version > 0),
    constraint ltl_document_state_check check (
        document_state in ('required', 'generated', 'linked', 'uploaded', 'review_required', 'approved', 'voided')
    ),
    constraint ltl_document_export_state_check check (
        export_state in ('not_exported', 'exported', 'failed', 'redacted')
    )
);

create index if not exists ltl_order_document_links_company_order_idx
    on ltl_order_document_links(company_name, order_id, document_type, document_state);

create index if not exists ltl_order_document_links_company_document_idx
    on ltl_order_document_links(company_name, document_id)
    where document_id is not null;

create table if not exists ltl_order_tracking_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    tracking_status text not null default 'not_started',
    last_event_status text,
    last_event_at timestamptz,
    last_location text,
    eta_at timestamptz,
    eta_confidence text not null default 'unknown',
    stale boolean not null default false,
    provider_state text not null default 'not_connected',
    event_count integer not null default 0,
    updated_at timestamptz not null default now(),
    constraint ltl_tracking_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_tracking_event_count_non_negative check (event_count >= 0),
    constraint ltl_tracking_status_check check (
        tracking_status in ('not_started', 'pickup', 'in_transit', 'terminal', 'out_for_delivery', 'delivered', 'exception', 'refused')
    ),
    constraint ltl_tracking_eta_confidence_check check (
        eta_confidence in ('unknown', 'low', 'medium', 'high')
    )
);

create unique index if not exists ltl_order_tracking_state_company_order_uidx
    on ltl_order_tracking_state(company_name, order_id);

create index if not exists ltl_order_tracking_state_company_stale_idx
    on ltl_order_tracking_state(company_name, stale, updated_at desc);

create table if not exists ltl_order_billing_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    billing_state text not null default 'not_ready',
    readiness_blockers jsonb not null default '[]'::jsonb,
    handoff_id text,
    invoice_id uuid,
    carrier_invoice_state text not null default 'not_received',
    margin_approval_state text not null default 'not_required',
    rebill_state text not null default 'none',
    updated_at timestamptz not null default now(),
    constraint ltl_billing_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_billing_state_check check (
        billing_state in ('not_ready', 'blocked', 'ready', 'handed_off', 'invoiced', 'closed')
    ),
    constraint ltl_billing_invoice_state_check check (
        carrier_invoice_state in ('not_received', 'received', 'matched', 'variance', 'disputed', 'approved')
    )
);

create unique index if not exists ltl_order_billing_state_company_order_uidx
    on ltl_order_billing_state(company_name, order_id);

create index if not exists ltl_order_billing_state_company_state_idx
    on ltl_order_billing_state(company_name, billing_state, updated_at desc);

create table if not exists ltl_order_claims_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    claim_id text,
    claim_state text not null default 'none',
    osd_state text not null default 'none',
    reweigh_reclass_state text not null default 'none',
    delivery_receipt_state text not null default 'not_received',
    evidence_document_ids uuid[] not null default '{}',
    deadline_at timestamptz,
    updated_at timestamptz not null default now(),
    constraint ltl_claims_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_claim_state_check check (
        claim_state in ('none', 'draft', 'submitted', 'in_review', 'approved', 'denied', 'closed')
    )
);

create index if not exists ltl_order_claims_state_company_order_idx
    on ltl_order_claims_state(company_name, order_id, claim_state);

create index if not exists ltl_order_claims_state_company_deadline_idx
    on ltl_order_claims_state(company_name, deadline_at, claim_state)
    where deadline_at is not null;

create table if not exists ltl_order_lifecycle_state (
    id uuid primary key,
    company_name text not null,
    order_id uuid not null references ltl_orders(id) on delete cascade,
    current_status text not null,
    previous_status text,
    reason_code text,
    reason_note text,
    actor_user_id uuid,
    actor_email text,
    occurred_at timestamptz not null default now(),
    correlation_id text,
    idempotency_key text,
    created_at timestamptz not null default now(),
    constraint ltl_lifecycle_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_lifecycle_status_not_blank check (length(trim(current_status)) > 0)
);

create index if not exists ltl_order_lifecycle_state_company_order_idx
    on ltl_order_lifecycle_state(company_name, order_id, occurred_at desc);

create index if not exists ltl_order_lifecycle_state_company_correlation_idx
    on ltl_order_lifecycle_state(company_name, correlation_id)
    where correlation_id is not null;

create table if not exists ltl_order_audit_events (
    id uuid primary key,
    company_name text not null,
    order_id uuid references ltl_orders(id) on delete set null,
    route text not null,
    operation text not null,
    actor_user_id uuid,
    actor_email text,
    correlation_id text,
    idempotency_key text,
    search_audit_log_id uuid,
    before_snapshot jsonb,
    after_snapshot jsonb,
    changed_fields jsonb not null default '[]'::jsonb,
    redacted_fields jsonb not null default '[]'::jsonb,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint ltl_audit_company_not_blank check (length(trim(company_name)) > 0),
    constraint ltl_audit_route_not_blank check (length(trim(route)) > 0 and length(route) <= 240),
    constraint ltl_audit_operation_not_blank check (length(trim(operation)) > 0 and length(operation) <= 120)
);

create index if not exists ltl_order_audit_events_company_order_idx
    on ltl_order_audit_events(company_name, order_id, created_at desc)
    where order_id is not null;

create index if not exists ltl_order_audit_events_company_operation_idx
    on ltl_order_audit_events(company_name, operation, created_at desc);

create index if not exists ltl_order_audit_events_company_route_idx
    on ltl_order_audit_events(company_name, route, created_at desc);

create index if not exists ltl_order_audit_events_company_correlation_idx
    on ltl_order_audit_events(company_name, correlation_id, created_at desc)
    where correlation_id is not null;
