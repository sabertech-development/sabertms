create table if not exists customer_carrier_preferences (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    preferred_carrier_ids uuid[] not null default '{}'::uuid[],
    backup_carrier_ids uuid[] not null default '{}'::uuid[],
    preferred_carrier_notes text,
    backup_carrier_notes text,
    sensitive_carrier_notes text,
    assignment_instructions text,
    apply_to_assignment boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_carrier_preferences_company_customer_unique unique (company_name, customer_id),
    constraint customer_carrier_preferences_preferred_limit check (cardinality(preferred_carrier_ids) <= 200),
    constraint customer_carrier_preferences_backup_limit check (cardinality(backup_carrier_ids) <= 200)
);

create index if not exists customer_carrier_preferences_company_customer_idx
    on customer_carrier_preferences (company_name, customer_id);

create index if not exists customer_carrier_preferences_preferred_gin_idx
    on customer_carrier_preferences using gin (preferred_carrier_ids);

create index if not exists customer_carrier_preferences_backup_gin_idx
    on customer_carrier_preferences using gin (backup_carrier_ids);
