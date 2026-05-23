create table if not exists customers (
    id uuid primary key,
    name text not null,
    status text not null default 'active',
    external_ref text,
    email text,
    phone text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists carriers (
    id uuid primary key,
    name text not null,
    status text not null default 'active',
    mc_number text,
    dot_number text,
    email text,
    phone text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists locations (
    id uuid primary key,
    name text not null,
    city text,
    state text,
    postal_code text,
    country text not null default 'US',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists contacts (
    id uuid primary key,
    entity_type text not null,
    entity_id uuid,
    name text not null,
    email text,
    phone text,
    role text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists customers_name_idx on customers(name);
create index if not exists customers_status_idx on customers(status);
create index if not exists customers_external_ref_idx on customers(external_ref);

create index if not exists carriers_name_idx on carriers(name);
create index if not exists carriers_status_idx on carriers(status);
create index if not exists carriers_mc_number_idx on carriers(mc_number);
create index if not exists carriers_dot_number_idx on carriers(dot_number);

create index if not exists locations_name_idx on locations(name);
create index if not exists locations_city_state_idx on locations(city, state);

create index if not exists contacts_name_idx on contacts(name);
create index if not exists contacts_entity_idx on contacts(entity_type, entity_id);
