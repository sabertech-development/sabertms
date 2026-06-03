begin;

-- Demo pack is scoped only to the XYZ XPRESS LTD demo account.
-- It must never seed global/base data or leak into other signed-up companies.

update users
set
    display_name = 'XYZ Xpress Demo Operator',
    company_name = 'XYZ XPRESS LTD',
    disabled = false,
    updated_at = now()
where lower(email) = 'info@xyzxpressltd.com';

insert into users (
    id,
    email,
    display_name,
    password_hash,
    company_name,
    disabled,
    created_at,
    updated_at
)
select
    '01370000-0000-4000-8000-000000000001',
    'info@xyzxpressltd.com',
    'XYZ Xpress Demo Operator',
    '$argon2id$v=19$m=19456,t=2,p=1$xyzxpressdemo$demo-account-reset-required',
    'XYZ XPRESS LTD',
    false,
    now(),
    now()
where not exists (
    select 1
    from users
    where lower(email) = 'info@xyzxpressltd.com'
);

insert into user_roles (user_id, role_id)
select u.id, r.id
from users u
join roles r on r.name = 'search_admin'
where lower(u.email) = 'info@xyzxpressltd.com'
on conflict do nothing;

insert into customers (
    id,
    name,
    status,
    external_ref,
    email,
    phone,
    company_name,
    legal_name,
    account_owner,
    customer_type,
    primary_contact,
    billing_contact,
    payment_terms,
    credit_status,
    credit_limit,
    service_level,
    notes,
    created_at,
    updated_at
) values (
    '01370000-0000-4000-8000-000000000101',
    'Atlas Refrigerated Foods',
    'active',
    'XYZ-DEMO-CUST-ATLAS',
    'operations@atlasrefrigerated.example',
    '555-0104',
    'XYZ XPRESS LTD',
    'Atlas Refrigerated Foods LLC',
    'XYZ Xpress Demo Operator',
    'shipper',
    'Morgan Hale, operations@atlasrefrigerated.example, 555-0104',
    'billing@atlasrefrigerated.example',
    'Net 30',
    'approved',
    '250000.00',
    'Reefer priority',
    'demo_pack account-scoped customer for operations testing.',
    now(),
    now()
)
on conflict (id) do update
set
    name = excluded.name,
    status = excluded.status,
    external_ref = excluded.external_ref,
    email = excluded.email,
    phone = excluded.phone,
    company_name = excluded.company_name,
    legal_name = excluded.legal_name,
    account_owner = excluded.account_owner,
    customer_type = excluded.customer_type,
    primary_contact = excluded.primary_contact,
    billing_contact = excluded.billing_contact,
    payment_terms = excluded.payment_terms,
    credit_status = excluded.credit_status,
    credit_limit = excluded.credit_limit,
    service_level = excluded.service_level,
    notes = excluded.notes,
    updated_at = now()
where customers.company_name = 'XYZ XPRESS LTD';

insert into carriers (
    id,
    name,
    status,
    mc_number,
    dot_number,
    email,
    phone,
    company_name,
    carrier_type,
    owner,
    dispatch_contact,
    after_hours_contact,
    billing_contact,
    operating_regions,
    equipment_offered,
    notes,
    created_at,
    updated_at
) values (
    '01370000-0000-4000-8000-000000000201',
    'Blue Ridge Carrier Group',
    'active',
    'MC-771204',
    'DOT-1842330',
    'dispatch@blueridgecarrier.example',
    '555-0118',
    'XYZ XPRESS LTD',
    'contract',
    'XYZ Xpress Demo Operator',
    'Jamie Porter, dispatch@blueridgecarrier.example, 555-0118',
    '555-0119',
    'billing@blueridgecarrier.example',
    'Southeast, Midwest',
    'Reefer, Dry Van, Box Truck',
    'demo_pack account-scoped carrier for operations testing.',
    now(),
    now()
)
on conflict (id) do update
set
    name = excluded.name,
    status = excluded.status,
    mc_number = excluded.mc_number,
    dot_number = excluded.dot_number,
    email = excluded.email,
    phone = excluded.phone,
    company_name = excluded.company_name,
    carrier_type = excluded.carrier_type,
    owner = excluded.owner,
    dispatch_contact = excluded.dispatch_contact,
    after_hours_contact = excluded.after_hours_contact,
    billing_contact = excluded.billing_contact,
    operating_regions = excluded.operating_regions,
    equipment_offered = excluded.equipment_offered,
    notes = excluded.notes,
    updated_at = now()
where carriers.company_name = 'XYZ XPRESS LTD';

insert into locations (
    id,
    name,
    city,
    state,
    postal_code,
    country,
    company_name,
    location_type,
    status,
    address,
    timezone,
    primary_contact,
    dispatch_instructions,
    owner,
    customer_location_type,
    appointment_rules,
    dock_rules,
    facility_contact,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000301',
    'Atlas Cold Storage - Dallas',
    'Dallas',
    'TX',
    '75212',
    'US',
    'XYZ XPRESS LTD',
    'shipper',
    'active',
    '4100 Freezer Way, Dallas, TX 75212',
    'America/Chicago',
    'Riley Simmons, dock.dallas@atlasrefrigerated.example, 555-0140',
    'Check in at guard shack. Reefer must arrive pre-cooled.',
    'XYZ Xpress Demo Operator',
    'shipper',
    'Appointment required, 30 minute grace window.',
    'Door assignment by appointment desk.',
    'Riley Simmons',
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000302',
    'Metro Fresh DC - Atlanta',
    'Atlanta',
    'GA',
    '30336',
    'US',
    'XYZ XPRESS LTD',
    'consignee',
    'active',
    '800 Produce Park, Atlanta, GA 30336',
    'America/New_York',
    'Casey Nguyen, receiving@metrofresh.example, 555-0181',
    'Call receiving one hour before arrival.',
    'XYZ Xpress Demo Operator',
    'consignee',
    'Delivery appointment required.',
    'Use west gate for inbound refrigerated freight.',
    'Casey Nguyen',
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000303',
    'XYZ Cross Dock - Memphis',
    'Memphis',
    'TN',
    '38118',
    'US',
    'XYZ XPRESS LTD',
    'terminal',
    'active',
    '120 Intermodal Drive, Memphis, TN 38118',
    'America/Chicago',
    'Devon Clark, dock@xyzxpressltd.example, 555-0199',
    'LTL consolidation demo stop.',
    'XYZ Xpress Demo Operator',
    'cross_dock',
    'No appointment required for demo freight.',
    'Stage pallets by route code.',
    'Devon Clark',
    now(),
    now()
)
on conflict (id) do update
set
    name = excluded.name,
    city = excluded.city,
    state = excluded.state,
    postal_code = excluded.postal_code,
    country = excluded.country,
    company_name = excluded.company_name,
    location_type = excluded.location_type,
    status = excluded.status,
    address = excluded.address,
    timezone = excluded.timezone,
    primary_contact = excluded.primary_contact,
    dispatch_instructions = excluded.dispatch_instructions,
    owner = excluded.owner,
    customer_location_type = excluded.customer_location_type,
    appointment_rules = excluded.appointment_rules,
    dock_rules = excluded.dock_rules,
    facility_contact = excluded.facility_contact,
    updated_at = now()
where locations.company_name = 'XYZ XPRESS LTD';

insert into loads (
    id,
    load_number,
    status,
    customer_id,
    origin_location_id,
    destination_location_id,
    company_name,
    assigned_user_id,
    stloads_state,
    stloads_remote_load_id,
    stloads_last_event_id,
    carrier_assignment_state,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000401',
    'XYZ-DEMO-1001',
    'in_transit',
    '01370000-0000-4000-8000-000000000101',
    '01370000-0000-4000-8000-000000000301',
    '01370000-0000-4000-8000-000000000302',
    'XYZ XPRESS LTD',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    'posted',
    'STL-XYZ-1001',
    'evt-xyz-1001-posted',
    'assigned',
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000402',
    'XYZ-LTL-2001',
    'pending_pickup',
    '01370000-0000-4000-8000-000000000101',
    '01370000-0000-4000-8000-000000000303',
    '01370000-0000-4000-8000-000000000302',
    'XYZ XPRESS LTD',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    'queued',
    'STL-XYZ-LTL-2001',
    'evt-xyz-ltl-queued',
    'assigned',
    now(),
    now()
)
on conflict (id) do update
set
    load_number = excluded.load_number,
    status = excluded.status,
    customer_id = excluded.customer_id,
    origin_location_id = excluded.origin_location_id,
    destination_location_id = excluded.destination_location_id,
    company_name = excluded.company_name,
    assigned_user_id = excluded.assigned_user_id,
    stloads_state = excluded.stloads_state,
    stloads_remote_load_id = excluded.stloads_remote_load_id,
    stloads_last_event_id = excluded.stloads_last_event_id,
    carrier_assignment_state = excluded.carrier_assignment_state,
    updated_at = now()
where loads.company_name = 'XYZ XPRESS LTD';

insert into load_events (
    id,
    load_id,
    event_type,
    event_data,
    actor_user_id,
    created_at
) values
(
    '01370000-0000-4000-8000-000000000501',
    '01370000-0000-4000-8000-000000000401',
    'customer_tender_received',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD", "source": "edi", "transaction_set": "204", "customer": "Atlas Refrigerated Foods", "pickup_at": "tomorrow 08:00 America/Chicago", "delivery_at": "next day 16:00 America/New_York", "equipment": "Reefer", "rate": "4200.00"}'::jsonb,
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() - interval '2 hours'
),
(
    '01370000-0000-4000-8000-000000000502',
    '01370000-0000-4000-8000-000000000401',
    'tracking_check_call',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD", "carrier": "Blue Ridge Carrier Group", "city": "Texarkana", "state": "AR", "eta": "on schedule", "temperature_f": 34, "source": "carrier call"}'::jsonb,
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() - interval '35 minutes'
),
(
    '01370000-0000-4000-8000-000000000503',
    '01370000-0000-4000-8000-000000000401',
    'stloads_push',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD", "loadboard_source_id": "stloads", "push_status": "posted", "remote_load_id": "STL-XYZ-1001"}'::jsonb,
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() - interval '90 minutes'
),
(
    '01370000-0000-4000-8000-000000000504',
    '01370000-0000-4000-8000-000000000402',
    'ltl_demo_order_created',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD", "mode": "ltl", "ltl_demo": true, "pro_number": "XYZPRO2001", "freight_class": "70", "nmfc": "72980", "pallets": 6, "accessorials": ["liftgate", "appointment"], "pickup_at": "tomorrow 10:00 America/Chicago", "delivery_at": "third day 15:00 America/New_York"}'::jsonb,
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() - interval '1 hour'
)
on conflict (id) do update
set
    load_id = excluded.load_id,
    event_type = excluded.event_type,
    event_data = excluded.event_data,
    actor_user_id = excluded.actor_user_id,
    created_at = excluded.created_at;

insert into tasks (
    id,
    entity_type,
    entity_id,
    title,
    status,
    assigned_user_id,
    due_at,
    priority,
    queue,
    source,
    created_by_user_id,
    source_record_ref,
    task_type,
    company_name,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000601',
    'load',
    '01370000-0000-4000-8000-000000000401',
    'Confirm reefer temperature on XYZ-DEMO-1001',
    'open',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() + interval '30 minutes',
    'high',
    'tracking',
    'demo_pack',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    'XYZ-DEMO-1001',
    'tracking_check',
    'XYZ XPRESS LTD',
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000602',
    'load',
    '01370000-0000-4000-8000-000000000402',
    'Review LTL appointment requirements',
    'open',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() + interval '4 hours',
    'normal',
    'ltl',
    'demo_pack',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    'XYZ-LTL-2001',
    'load_follow_up',
    'XYZ XPRESS LTD',
    now(),
    now()
)
on conflict (id) do update
set
    entity_type = excluded.entity_type,
    entity_id = excluded.entity_id,
    title = excluded.title,
    status = excluded.status,
    assigned_user_id = excluded.assigned_user_id,
    due_at = excluded.due_at,
    priority = excluded.priority,
    queue = excluded.queue,
    source = excluded.source,
    created_by_user_id = excluded.created_by_user_id,
    source_record_ref = excluded.source_record_ref,
    task_type = excluded.task_type,
    company_name = excluded.company_name,
    updated_at = now()
where tasks.company_name = 'XYZ XPRESS LTD';

insert into documents (
    id,
    entity_type,
    entity_id,
    file_name,
    document_type,
    status,
    company_name,
    source,
    external_source_id,
    original_file_name,
    content_type,
    immutable_original_object_key,
    storage_bucket,
    storage_object_key,
    storage_signed_url_policy,
    storage_encryption,
    storage_metadata,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000701',
    'load',
    '01370000-0000-4000-8000-000000000401',
    'XYZ-DEMO-1001-rate-confirmation.pdf',
    'rate_confirmation',
    'active',
    'XYZ XPRESS LTD',
    'api',
    'XYZ-DEMO-1001',
    'XYZ-DEMO-1001-rate-confirmation.pdf',
    'application/pdf',
    'documents/xyz_xpress_ltd/01370000-0000-4000-8000-000000000701/original/demo-rate-confirmation',
    'sabertms-demo',
    'tenants/xyz_xpress_ltd/demo/XYZ-DEMO-1001-rate-confirmation.pdf',
    'session_scoped_15m',
    'AES256',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD"}'::jsonb,
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000702',
    'load',
    '01370000-0000-4000-8000-000000000401',
    'XYZ-DEMO-1001-bol.pdf',
    'bol',
    'active',
    'XYZ XPRESS LTD',
    'api',
    'XYZ-DEMO-1001',
    'XYZ-DEMO-1001-bol.pdf',
    'application/pdf',
    'documents/xyz_xpress_ltd/01370000-0000-4000-8000-000000000702/original/demo-bol',
    'sabertms-demo',
    'tenants/xyz_xpress_ltd/demo/XYZ-DEMO-1001-bol.pdf',
    'session_scoped_15m',
    'AES256',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD"}'::jsonb,
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000000703',
    'load',
    '01370000-0000-4000-8000-000000000402',
    'XYZ-LTL-2001-labels.pdf',
    'ltl_label',
    'active',
    'XYZ XPRESS LTD',
    'api',
    'XYZ-LTL-2001',
    'XYZ-LTL-2001-labels.pdf',
    'application/pdf',
    'documents/xyz_xpress_ltd/01370000-0000-4000-8000-000000000703/original/demo-ltl-labels',
    'sabertms-demo',
    'tenants/xyz_xpress_ltd/demo/XYZ-LTL-2001-labels.pdf',
    'session_scoped_15m',
    'AES256',
    '{"demo_pack": true, "company_name": "XYZ XPRESS LTD"}'::jsonb,
    now(),
    now()
)
on conflict (id) do update
set
    entity_type = excluded.entity_type,
    entity_id = excluded.entity_id,
    file_name = excluded.file_name,
    document_type = excluded.document_type,
    status = excluded.status,
    company_name = excluded.company_name,
    source = excluded.source,
    external_source_id = excluded.external_source_id,
    original_file_name = excluded.original_file_name,
    content_type = excluded.content_type,
    immutable_original_object_key = excluded.immutable_original_object_key,
    storage_bucket = excluded.storage_bucket,
    storage_object_key = excluded.storage_object_key,
    storage_signed_url_policy = excluded.storage_signed_url_policy,
    storage_encryption = excluded.storage_encryption,
    storage_metadata = excluded.storage_metadata,
    updated_at = now()
where documents.company_name = 'XYZ XPRESS LTD';

insert into messages (
    id,
    entity_type,
    entity_id,
    subject,
    body,
    channel,
    status,
    company_name,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000801',
    'load',
    '01370000-0000-4000-8000-000000000401',
    'XYZ-DEMO-1001 tracking update',
    'Carrier confirmed on-time delivery and reefer temperature within range.',
    'email',
    'open',
    'XYZ XPRESS LTD',
    now(),
    now()
)
on conflict (id) do update
set
    entity_type = excluded.entity_type,
    entity_id = excluded.entity_id,
    subject = excluded.subject,
    body = excluded.body,
    channel = excluded.channel,
    status = excluded.status,
    company_name = excluded.company_name,
    updated_at = now()
where messages.company_name = 'XYZ XPRESS LTD';

insert into invoices (
    id,
    invoice_number,
    load_id,
    customer_id,
    status,
    total_amount,
    company_name,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000000901',
    'XYZ-DEMO-INV-1001',
    '01370000-0000-4000-8000-000000000401',
    '01370000-0000-4000-8000-000000000101',
    'ready',
    4200.00,
    'XYZ XPRESS LTD',
    now(),
    now()
)
on conflict (id) do update
set
    invoice_number = excluded.invoice_number,
    load_id = excluded.load_id,
    customer_id = excluded.customer_id,
    status = excluded.status,
    total_amount = excluded.total_amount,
    company_name = excluded.company_name,
    updated_at = now()
where invoices.company_name = 'XYZ XPRESS LTD';

insert into customer_tenders (
    id,
    company_name,
    source,
    customer,
    origin,
    destination,
    pickup_at,
    delivery_at,
    rate,
    reference_numbers,
    notes,
    state,
    load_id,
    created_by,
    updated_by,
    response_deadline_at,
    owner,
    pickup_window_start,
    pickup_window_end,
    delivery_window_start,
    delivery_window_end,
    lane,
    mode,
    equipment,
    validation_state,
    pricing_state,
    capacity_state,
    duplicate_state,
    edi_api_state,
    trading_partner,
    created_at,
    updated_at
) values (
    '01370000-0000-4000-8000-000000001001',
    'XYZ XPRESS LTD',
    'edi',
    'Atlas Refrigerated Foods',
    'Dallas, TX',
    'Atlanta, GA',
    now() + interval '4 hours',
    now() + interval '1 day 7 hours',
    '4200.00',
    array['PO-XYZ-8841', 'BOL-DEMO-1001'],
    'demo_pack EDI tender for XYZ XPRESS LTD only.',
    'received',
    '01370000-0000-4000-8000-000000000401',
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    now() + interval '90 minutes',
    'XYZ Xpress Demo Operator',
    now() + interval '4 hours',
    now() + interval '5 hours',
    now() + interval '1 day 6 hours',
    now() + interval '1 day 8 hours',
    'Dallas, TX -> Atlanta, GA',
    'truckload',
    'Reefer',
    'ready',
    'priced',
    'covered',
    'clear',
    'received',
    'ATLAS-EDI',
    now(),
    now()
)
on conflict (id) do update
set
    company_name = excluded.company_name,
    source = excluded.source,
    customer = excluded.customer,
    origin = excluded.origin,
    destination = excluded.destination,
    pickup_at = excluded.pickup_at,
    delivery_at = excluded.delivery_at,
    rate = excluded.rate,
    reference_numbers = excluded.reference_numbers,
    notes = excluded.notes,
    state = excluded.state,
    load_id = excluded.load_id,
    created_by = excluded.created_by,
    updated_by = excluded.updated_by,
    response_deadline_at = excluded.response_deadline_at,
    owner = excluded.owner,
    pickup_window_start = excluded.pickup_window_start,
    pickup_window_end = excluded.pickup_window_end,
    delivery_window_start = excluded.delivery_window_start,
    delivery_window_end = excluded.delivery_window_end,
    lane = excluded.lane,
    mode = excluded.mode,
    equipment = excluded.equipment,
    validation_state = excluded.validation_state,
    pricing_state = excluded.pricing_state,
    capacity_state = excluded.capacity_state,
    duplicate_state = excluded.duplicate_state,
    edi_api_state = excluded.edi_api_state,
    trading_partner = excluded.trading_partner,
    updated_at = now()
where customer_tenders.company_name = 'XYZ XPRESS LTD';

insert into document_template_seed_templates (
    id,
    company_name,
    template_id,
    template_name,
    template_type,
    template_version,
    draft_json,
    source,
    edited_by_company,
    generation_enabled,
    seed_validation_state,
    created_at,
    updated_at
) values
(
    '01370000-0000-4000-8000-000000002001',
    'XYZ XPRESS LTD',
    'xyz-demo-rate-confirmation',
    'XYZ Demo Rate Confirmation',
    'rate_confirmation',
    'v1',
    '{"demo_pack": true, "template_type": "rate_confirmation", "template_body": "Rate confirmation {{load.number}}\\nCarrier {{carrier.name}}\\nRate {{pricing.total_rate}}\\nTemperature {{load.temperature_requirement}}"}'::jsonb,
    'demo_pack',
    false,
    true,
    'validated',
    now(),
    now()
),
(
    '01370000-0000-4000-8000-000000002002',
    'XYZ XPRESS LTD',
    'xyz-demo-bol',
    'XYZ Demo Bill of Lading',
    'bol',
    'v1',
    '{"demo_pack": true, "template_type": "bol", "template_body": "BOL {{load.number}}\\nPickup {{stop.pickup_city}}\\nDelivery {{stop.delivery_city}}\\nCustomer {{customer.name}}"}'::jsonb,
    'demo_pack',
    false,
    true,
    'validated',
    now(),
    now()
)
on conflict (company_name, template_type) do update
set
    template_id = excluded.template_id,
    template_name = excluded.template_name,
    template_version = excluded.template_version,
    draft_json = excluded.draft_json,
    source = excluded.source,
    edited_by_company = excluded.edited_by_company,
    generation_enabled = excluded.generation_enabled,
    seed_validation_state = excluded.seed_validation_state,
    updated_at = now()
where document_template_seed_templates.company_name = 'XYZ XPRESS LTD';

insert into dashboard_preferences (
    user_id,
    company_name,
    layout,
    density,
    columns,
    open_sections,
    inspector_width_px,
    inspector_pinned,
    inspector_collapsed,
    active_layout_id,
    saved_layouts,
    created_at,
    updated_at
) values (
    (select id from users where lower(email) = 'info@xyzxpressltd.com' limit 1),
    'XYZ XPRESS LTD',
    '[{"demo_pack":true,"section":"operations"}]'::jsonb,
    'compact',
    '["load_number","status","customer","origin","destination","carrier","next_action"]'::jsonb,
    '["loads","tracking","tasks","edi_tenders","documents","load_boards"]'::jsonb,
    360,
    true,
    false,
    'xyz-demo-operations',
    '[{"id":"xyz-demo-operations","name":"XYZ Operations Demo","demo_pack":true}]'::jsonb,
    now(),
    now()
)
on conflict (user_id) do update
set
    company_name = excluded.company_name,
    layout = excluded.layout,
    density = excluded.density,
    columns = excluded.columns,
    open_sections = excluded.open_sections,
    inspector_width_px = excluded.inspector_width_px,
    inspector_pinned = excluded.inspector_pinned,
    inspector_collapsed = excluded.inspector_collapsed,
    active_layout_id = excluded.active_layout_id,
    saved_layouts = excluded.saved_layouts,
    updated_at = now()
where dashboard_preferences.company_name = 'XYZ XPRESS LTD';

commit;
