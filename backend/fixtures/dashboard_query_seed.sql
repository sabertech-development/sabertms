-- Repeatable local-only dashboard query fixture for Saber TMS.
-- Run after migrations against a development database:
--   psql "$env:DATABASE_URL" -f backend/fixtures/dashboard_query_seed.sql
--
-- The fixture is company-scoped to "Saber Dashboard Query Test" and is idempotent.
-- It covers dashboard-fixture-summary, dashboard-fixture-loads,
-- dashboard-fixture-exceptions, dashboard-fixture-tasks, dashboard-fixture-health,
-- dashboard-fixture-activity, and dashboard-fixture-preferences.

begin;

insert into users (id, email, display_name, password_hash, company_name, disabled, created_at, updated_at)
values
    (
        'd0000000-0000-4000-8000-000000000001',
        'dashboard.operator@example.test',
        'Dashboard Operator',
        '$argon2id$v=19$m=19456,t=2,p=1$c2FiZXJ0bXM$c2FiZXJ0bXM',
        'Saber Dashboard Query Test',
        false,
        now(),
        now()
    )
on conflict (id) do update set
    email = excluded.email,
    display_name = excluded.display_name,
    company_name = excluded.company_name,
    disabled = excluded.disabled,
    updated_at = excluded.updated_at;

insert into user_roles (user_id, role_id)
select 'd0000000-0000-4000-8000-000000000001'::uuid, roles.id
from roles
where roles.name = 'search_admin'
on conflict (user_id, role_id) do nothing;

insert into customers (id, name, status, external_ref, email, phone, company_name, created_at, updated_at)
values (
    'd1000000-0000-4000-8000-000000000001',
    'Dashboard Fixture Customer',
    'active',
    'dashboard-fixture-summary',
    'dashboard.customer@example.test',
    '(214) 555-0101',
    'Saber Dashboard Query Test',
    now() - interval '4 hours',
    now() - interval '30 minutes'
)
on conflict (id) do update set
    name = excluded.name,
    status = excluded.status,
    external_ref = excluded.external_ref,
    email = excluded.email,
    phone = excluded.phone,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into carriers (id, name, status, mc_number, dot_number, email, phone, company_name, created_at, updated_at)
values (
    'd2000000-0000-4000-8000-000000000001',
    'Dashboard Fixture Carrier',
    'active',
    'MC900001',
    'DOT900001',
    'dashboard.carrier@example.test',
    '(972) 555-0102',
    'Saber Dashboard Query Test',
    now() - interval '4 hours',
    now() - interval '25 minutes'
)
on conflict (id) do update set
    name = excluded.name,
    status = excluded.status,
    mc_number = excluded.mc_number,
    dot_number = excluded.dot_number,
    email = excluded.email,
    phone = excluded.phone,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into locations (id, name, city, state, postal_code, country, company_name, created_at, updated_at)
values
    (
        'd3000000-0000-4000-8000-000000000001',
        'Dashboard Fixture Origin',
        'Dallas',
        'TX',
        '75201',
        'US',
        'Saber Dashboard Query Test',
        now() - interval '4 hours',
        now() - interval '24 minutes'
    ),
    (
        'd3000000-0000-4000-8000-000000000002',
        'Dashboard Fixture Destination',
        'Austin',
        'TX',
        '78701',
        'US',
        'Saber Dashboard Query Test',
        now() - interval '4 hours',
        now() - interval '23 minutes'
    )
on conflict (id) do update set
    name = excluded.name,
    city = excluded.city,
    state = excluded.state,
    postal_code = excluded.postal_code,
    country = excluded.country,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into loads (
    id,
    load_number,
    status,
    customer_id,
    origin_location_id,
    destination_location_id,
    company_name,
    created_at,
    updated_at
)
values (
    'd4000000-0000-4000-8000-000000000001',
    'dashboard-fixture-loads',
    'entered',
    'd1000000-0000-4000-8000-000000000001',
    'd3000000-0000-4000-8000-000000000001',
    'd3000000-0000-4000-8000-000000000002',
    'Saber Dashboard Query Test',
    now() - interval '3 hours',
    now() - interval '20 minutes'
)
on conflict (id) do update set
    load_number = excluded.load_number,
    status = excluded.status,
    customer_id = excluded.customer_id,
    origin_location_id = excluded.origin_location_id,
    destination_location_id = excluded.destination_location_id,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into load_events (id, load_id, event_type, event_data, actor_user_id, created_at)
values
    (
        'd5000000-0000-4000-8000-000000000001',
        'd4000000-0000-4000-8000-000000000001',
        'dashboard-fixture-activity',
        jsonb_build_object(
            'pickup_at', (now() + interval '2 hours')::text,
            'delivery_at', (now() + interval '8 hours')::text,
            'carrier', 'Dashboard Fixture Carrier',
            'carrier_id', 'd2000000-0000-4000-8000-000000000001'
        ),
        'd0000000-0000-4000-8000-000000000001',
        now() - interval '15 minutes'
    ),
    (
        'd5000000-0000-4000-8000-000000000002',
        'd4000000-0000-4000-8000-000000000001',
        'dashboard-fixture-loadboard',
        jsonb_build_object(
            'loadboard_source_id', 'dashboard-fixture-loadboard-source',
            'push_status', 'posted'
        ),
        'd0000000-0000-4000-8000-000000000001',
        now() - interval '10 minutes'
    )
on conflict (id) do update set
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
    company_name,
    created_at,
    updated_at
)
values
    (
        'd6000000-0000-4000-8000-000000000001',
        'task',
        'd4000000-0000-4000-8000-000000000001',
        'dashboard-fixture-tasks',
        'open',
        'd0000000-0000-4000-8000-000000000001',
        now() + interval '1 hour',
        'Saber Dashboard Query Test',
        now() - interval '2 hours',
        now() - interval '12 minutes'
    ),
    (
        'd6000000-0000-4000-8000-000000000002',
        'load',
        'd4000000-0000-4000-8000-000000000001',
        'dashboard-fixture-exceptions late pickup',
        'open',
        'd0000000-0000-4000-8000-000000000001',
        now() - interval '1 hour',
        'Saber Dashboard Query Test',
        now() - interval '2 hours',
        now() - interval '11 minutes'
    )
on conflict (id) do update set
    entity_type = excluded.entity_type,
    entity_id = excluded.entity_id,
    title = excluded.title,
    status = excluded.status,
    assigned_user_id = excluded.assigned_user_id,
    due_at = excluded.due_at,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into documents (id, entity_type, entity_id, file_name, document_type, status, company_name, created_at, updated_at)
values (
    'd7000000-0000-4000-8000-000000000001',
    'load',
    'd4000000-0000-4000-8000-000000000001',
    'dashboard-fixture-activity-bol.pdf',
    'bol',
    'ready',
    'Saber Dashboard Query Test',
    now() - interval '1 hour',
    now() - interval '9 minutes'
)
on conflict (id) do update set
    file_name = excluded.file_name,
    document_type = excluded.document_type,
    status = excluded.status,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into messages (id, entity_type, entity_id, subject, body, channel, status, company_name, created_at, updated_at)
values (
    'd8000000-0000-4000-8000-000000000001',
    'load',
    'd4000000-0000-4000-8000-000000000001',
    'dashboard-fixture-activity message',
    'Fixture activity message body',
    'email',
    'open',
    'Saber Dashboard Query Test',
    now() - interval '1 hour',
    now() - interval '8 minutes'
)
on conflict (id) do update set
    subject = excluded.subject,
    body = excluded.body,
    channel = excluded.channel,
    status = excluded.status,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into invoices (id, invoice_number, customer_id, load_id, status, total_amount, company_name, created_at, updated_at)
values (
    'd9000000-0000-4000-8000-000000000001',
    'dashboard-fixture-activity-invoice',
    'd1000000-0000-4000-8000-000000000001',
    'd4000000-0000-4000-8000-000000000001',
    'draft',
    1250.00,
    'Saber Dashboard Query Test',
    now() - interval '1 hour',
    now() - interval '7 minutes'
)
on conflict (id) do update set
    invoice_number = excluded.invoice_number,
    customer_id = excluded.customer_id,
    load_id = excluded.load_id,
    status = excluded.status,
    total_amount = excluded.total_amount,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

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
)
values (
    'd0000000-0000-4000-8000-000000000001',
    'Saber Dashboard Query Test',
    '["summary","load-console","exceptions","my-work","activity"]'::jsonb,
    'compact',
    '["load","status","customer","origin","destination","pickup","delivery","carrier","owner","updated"]'::jsonb,
    '["summary","load-console","exceptions","my-work","activity"]'::jsonb,
    380,
    true,
    false,
    'workspace',
    '[{"id":"workspace","label":"dashboard-fixture-preferences","layout":["summary","load-console","exceptions","my-work","activity"],"columns":["load","status","customer"],"open_sections":["summary","load-console"]}]'::jsonb,
    now() - interval '1 hour',
    now() - interval '6 minutes'
)
on conflict (user_id) do update set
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
    updated_at = excluded.updated_at;

-- dashboard-fixture-health is covered by the database readiness probe in dashboard_health.
analyze loads;
analyze load_events;
analyze tasks;
analyze dashboard_preferences;

commit;
