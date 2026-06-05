-- Location carrier links with carrier-specific terminal, yard, and shop rules.
-- Rollback: drop location_carrier_links after exporting carrier-specific location rules.

create table if not exists location_carrier_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    carrier_id uuid not null references carriers(id) on delete cascade,
    relationship_type text not null default 'terminal',
    active boolean not null default true,
    terminal_rules jsonb not null default '{}'::jsonb,
    yard_rules jsonb not null default '{}'::jsonb,
    shop_rules jsonb not null default '{}'::jsonb,
    notes text,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_carrier_links_relationship_check
        check (
            relationship_type in (
                'terminal',
                'yard',
                'shop',
                'home_terminal',
                'maintenance_shop',
                'drop_yard',
                'preferred',
                'restricted',
                'facility'
            )
        ),
    constraint location_carrier_links_rules_object_check
        check (
            jsonb_typeof(terminal_rules) = 'object'
            and jsonb_typeof(yard_rules) = 'object'
            and jsonb_typeof(shop_rules) = 'object'
        )
);

create unique index if not exists location_carrier_links_unique_idx
    on location_carrier_links(company_name, location_id, carrier_id);

create index if not exists location_carrier_links_location_idx
    on location_carrier_links(company_name, location_id, active, updated_at desc);

create index if not exists location_carrier_links_carrier_idx
    on location_carrier_links(company_name, carrier_id, active, updated_at desc);
