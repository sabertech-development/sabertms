-- Customer-specific New Load defaults.
--
-- Stores tenant-scoped defaults that the New Load workflow can apply when a
-- customer is selected. Mutations are owned by the existing Customers API.

create table if not exists customer_load_defaults (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    default_mode text,
    default_equipment_type text,
    default_commodity text,
    temperature_min_f numeric,
    temperature_max_f numeric,
    reference_requirements text[] not null default '{}',
    insurance_requirements text,
    special_instructions text,
    override_permission_required boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id),
    constraint customer_load_defaults_temperature_range_check check (
        temperature_min_f is null
        or temperature_max_f is null
        or temperature_min_f <= temperature_max_f
    )
);

create index if not exists customer_load_defaults_company_customer_idx
    on customer_load_defaults(company_name, customer_id);
