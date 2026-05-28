create table if not exists carrier_lanes (
    id uuid primary key,
    company_name text not null,
    carrier_id uuid not null references carriers(id) on delete cascade,
    lane_type text not null,
    origin text,
    destination text,
    region text,
    terminal_location_id uuid references locations(id) on delete set null,
    pricing_notes text,
    service_restrictions text,
    seasonal_notes text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint carrier_lanes_type_check check (
        lane_type in ('preferred', 'blocked', 'operating_region', 'terminal')
    ),
    constraint carrier_lanes_preferred_blocked_scope_check check (
        lane_type not in ('preferred', 'blocked')
        or (origin is not null and btrim(origin) <> '' and destination is not null and btrim(destination) <> '')
    ),
    constraint carrier_lanes_region_scope_check check (
        lane_type <> 'operating_region'
        or (region is not null and btrim(region) <> '')
    ),
    constraint carrier_lanes_terminal_scope_check check (
        lane_type <> 'terminal'
        or terminal_location_id is not null
    )
);

create index if not exists carrier_lanes_company_carrier_idx
    on carrier_lanes(company_name, carrier_id, active, updated_at desc, id);

create index if not exists carrier_lanes_company_type_idx
    on carrier_lanes(company_name, lane_type, active, updated_at desc, id);

create index if not exists carrier_lanes_company_region_idx
    on carrier_lanes(company_name, lower(region), active)
    where region is not null;

create index if not exists carrier_lanes_company_origin_destination_idx
    on carrier_lanes(company_name, lower(origin), lower(destination), active)
    where origin is not null and destination is not null;
