create table if not exists shippers (
    id uuid primary key,
    company_name text not null,
    name text not null,
    legal_name text,
    dba_name text,
    status text not null,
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
