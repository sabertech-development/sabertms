-- Repeatable local-only production-volume fixture for Saber TMS search.
-- Run after migrations against a development database:
--   psql "$env:DATABASE_URL" -f backend/fixtures/search_volume_seed.sql
--
-- The fixture is company-scoped to "Saber Volume Test" and idempotent.
-- It covers loads, load events, customers, carriers, locations, contacts,
-- documents, messages, invoices, tasks, and local loadboard rows.

begin;

create extension if not exists pg_trgm;

insert into customers (id, name, status, external_ref, email, phone, company_name, created_at, updated_at)
select
    ('10000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'Volume Customer ' || lpad(n::text, 5, '0'),
    case when n % 11 = 0 then 'hold' else 'active' end,
    'CUST-VOL-' || lpad(n::text, 5, '0'),
    'volume.customer.' || n || '@example.test',
    '(214) 555-' || lpad((n % 10000)::text, 4, '0'),
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    name = excluded.name,
    status = excluded.status,
    external_ref = excluded.external_ref,
    email = excluded.email,
    phone = excluded.phone,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into carriers (id, name, status, mc_number, dot_number, email, phone, company_name, created_at, updated_at)
select
    ('20000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'Volume Carrier ' || lpad(n::text, 5, '0'),
    case when n % 13 = 0 then 'inactive' else 'active' end,
    'MC' || lpad((700000 + n)::text, 6, '0'),
    'DOT' || lpad((900000 + n)::text, 6, '0'),
    'volume.carrier.' || n || '@example.test',
    '(972) 555-' || lpad((n % 10000)::text, 4, '0'),
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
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
select
    ('30000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'Volume Dock ' || lpad(n::text, 5, '0'),
    case n % 6
        when 0 then 'Dallas'
        when 1 then 'Fort Worth'
        when 2 then 'Houston'
        when 3 then 'San Antonio'
        when 4 then 'Austin'
        else 'El Paso'
    end,
    'TX',
    lpad((75000 + (n % 9000))::text, 5, '0'),
    'US',
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    name = excluded.name,
    city = excluded.city,
    state = excluded.state,
    postal_code = excluded.postal_code,
    country = excluded.country,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into loads (id, load_number, status, customer_id, origin_location_id, destination_location_id, company_name, created_at, updated_at)
select
    ('40000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'SBR-VOL-' || lpad(n::text, 6, '0'),
    case when n % 9 = 0 then 'delivered' when n % 5 = 0 then 'covered' else 'entered' end,
    ('10000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid,
    ('30000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid,
    ('30000000-0000-4000-8000-' || lpad(((n % 3000) + 1)::text, 12, '0'))::uuid,
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 5000) as n
on conflict (id) do update set
    load_number = excluded.load_number,
    status = excluded.status,
    customer_id = excluded.customer_id,
    origin_location_id = excluded.origin_location_id,
    destination_location_id = excluded.destination_location_id,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into loads (id, load_number, status, customer_id, origin_location_id, destination_location_id, company_name, created_at, updated_at)
select
    ('a0000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'STLB-VOL-' || lpad(n::text, 6, '0'),
    'posted',
    ('10000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid,
    ('30000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid,
    ('30000000-0000-4000-8000-' || lpad(((n % 3000) + 1)::text, 12, '0'))::uuid,
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 1500) as n
on conflict (id) do update set
    load_number = excluded.load_number,
    status = excluded.status,
    customer_id = excluded.customer_id,
    origin_location_id = excluded.origin_location_id,
    destination_location_id = excluded.destination_location_id,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into load_events (id, load_id, event_type, event_data, created_at)
select
    ('50000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    ('40000000-0000-4000-8000-' || lpad((((n - 1) % 5000) + 1)::text, 12, '0'))::uuid,
    case when n % 3 = 0 then 'status_changed' when n % 3 = 1 then 'document_added' else 'carrier_assigned' end,
    jsonb_build_object('source', 'volume_fixture', 'sequence', n),
    now() - (n || ' minutes')::interval
from generate_series(1, 8000) as n
on conflict (id) do update set
    load_id = excluded.load_id,
    event_type = excluded.event_type,
    event_data = excluded.event_data,
    created_at = excluded.created_at;

insert into contacts (id, entity_type, entity_id, name, email, phone, role, company_name, created_at, updated_at)
select
    ('60000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    case when n % 2 = 0 then 'customer' else 'carrier' end,
    case when n % 2 = 0
        then ('10000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid
        else ('20000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid
    end,
    'Volume Contact ' || lpad(n::text, 5, '0'),
    'volume.contact.' || n || '@example.test',
    '(469) 555-' || lpad((n % 10000)::text, 4, '0'),
    case when n % 2 = 0 then 'Shipping' else 'Dispatch' end,
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    entity_type = excluded.entity_type,
    entity_id = excluded.entity_id,
    name = excluded.name,
    email = excluded.email,
    phone = excluded.phone,
    role = excluded.role,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into documents (id, entity_type, entity_id, file_name, document_type, status, company_name, created_at, updated_at)
select
    ('70000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'load',
    ('40000000-0000-4000-8000-' || lpad((((n - 1) % 5000) + 1)::text, 12, '0'))::uuid,
    'volume-ratecon-' || lpad(n::text, 5, '0') || '.pdf',
    case when n % 4 = 0 then 'pod' else 'rate_confirmation' end,
    'active',
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    entity_id = excluded.entity_id,
    file_name = excluded.file_name,
    document_type = excluded.document_type,
    status = excluded.status,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into messages (id, entity_type, entity_id, subject, body, channel, status, company_name, created_at, updated_at)
select
    ('80000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'load',
    ('40000000-0000-4000-8000-' || lpad((((n - 1) % 5000) + 1)::text, 12, '0'))::uuid,
    'Volume load update ' || lpad(n::text, 5, '0'),
    'Fixture message body for normalized search and pagination verification ' || n,
    case when n % 2 = 0 then 'email' else 'sms' end,
    case when n % 7 = 0 then 'closed' else 'open' end,
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    entity_id = excluded.entity_id,
    subject = excluded.subject,
    body = excluded.body,
    channel = excluded.channel,
    status = excluded.status,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into tasks (id, entity_type, entity_id, title, status, due_at, company_name, created_at, updated_at)
select
    ('90000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'load',
    ('40000000-0000-4000-8000-' || lpad((((n - 1) % 5000) + 1)::text, 12, '0'))::uuid,
    'Volume follow up ' || lpad(n::text, 5, '0'),
    case when n % 6 = 0 then 'done' else 'open' end,
    now() + (n || ' minutes')::interval,
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    entity_id = excluded.entity_id,
    title = excluded.title,
    status = excluded.status,
    due_at = excluded.due_at,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

insert into invoices (id, invoice_number, load_id, customer_id, status, total_amount, company_name, created_at, updated_at)
select
    ('b0000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
    'INV-VOL-' || lpad(n::text, 6, '0'),
    ('40000000-0000-4000-8000-' || lpad((((n - 1) % 5000) + 1)::text, 12, '0'))::uuid,
    ('10000000-0000-4000-8000-' || lpad((((n - 1) % 3000) + 1)::text, 12, '0'))::uuid,
    case when n % 8 = 0 then 'paid' else 'draft' end,
    (1000 + (n % 5000))::numeric(12, 2),
    'Saber Volume Test',
    now() - (n || ' minutes')::interval,
    now() - (n || ' minutes')::interval
from generate_series(1, 3000) as n
on conflict (id) do update set
    invoice_number = excluded.invoice_number,
    load_id = excluded.load_id,
    customer_id = excluded.customer_id,
    status = excluded.status,
    total_amount = excluded.total_amount,
    company_name = excluded.company_name,
    updated_at = excluded.updated_at;

analyze loads;
analyze load_events;
analyze customers;
analyze carriers;
analyze locations;
analyze contacts;
analyze documents;
analyze messages;
analyze tasks;
analyze invoices;

commit;
