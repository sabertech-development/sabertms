-- Durable company-scoped customer links for reusable Location records.
-- Rollback: drop location_customer_links after exporting customer-specific location rules.

create table if not exists location_customer_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    customer_id uuid not null references customers(id) on delete cascade,
    relationship_type text not null default 'facility',
    active boolean not null default true,
    appointment_rules jsonb not null default '{}'::jsonb,
    access_rules jsonb not null default '{}'::jsonb,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_customer_links_relationship_check
        check (relationship_type in (
            'facility',
            'shipper',
            'receiver',
            'bill_to',
            'consignee',
            'third_party',
            'preferred',
            'restricted'
        )),
    constraint location_customer_links_rules_object_check
        check (jsonb_typeof(appointment_rules) = 'object' and jsonb_typeof(access_rules) = 'object')
);

create unique index if not exists location_customer_links_unique_idx
    on location_customer_links(company_name, location_id, customer_id);

create index if not exists location_customer_links_location_idx
    on location_customer_links(company_name, location_id, active, updated_at desc);

create index if not exists location_customer_links_customer_idx
    on location_customer_links(company_name, customer_id, active, updated_at desc);
