-- Customer lane preferences for New Load and tender conflict checks.
--
-- Stores tenant-scoped lane preference policy. Mutations are owned by the
-- Customers API and audit preference changes through search_audit_log.

create table if not exists customer_lane_preferences (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    preferred_lanes text[] not null default '{}',
    restricted_lanes text[] not null default '{}',
    preferred_equipment text[] not null default '{}',
    service_expectations text,
    special_instructions text,
    apply_to_new_load boolean not null default true,
    apply_to_tender boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_lane_preferences_company_customer_unique unique (company_name, customer_id),
    constraint customer_lane_preferences_lane_limit check (
        cardinality(preferred_lanes) <= 200
        and cardinality(restricted_lanes) <= 200
        and cardinality(preferred_equipment) <= 100
    )
);

create index if not exists customer_lane_preferences_company_customer_idx
    on customer_lane_preferences(company_name, customer_id);

create index if not exists customer_lane_preferences_preferred_lanes_gin_idx
    on customer_lane_preferences using gin(preferred_lanes);

create index if not exists customer_lane_preferences_restricted_lanes_gin_idx
    on customer_lane_preferences using gin(restricted_lanes);
