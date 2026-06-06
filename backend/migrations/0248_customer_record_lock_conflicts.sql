create table if not exists customer_record_lock_conflicts (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    customer_section text not null,
    expected_updated_at timestamptz,
    latest_updated_at timestamptz not null,
    attempted_version jsonb not null,
    current_version jsonb not null,
    conflict_code text not null,
    actor_user_id uuid references users(id) on delete set null,
    route text not null,
    resolved_at timestamptz,
    resolution_notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_record_lock_conflicts_section_check check (
        customer_section in (
            'customer_profile',
            'contacts',
            'locations',
            'billing_rules',
            'service_rules',
            'tender_rules',
            'contracts'
        )
    )
);

create index if not exists customer_record_lock_conflicts_customer_idx
    on customer_record_lock_conflicts (company_name, customer_id, created_at desc);

create index if not exists customer_record_lock_conflicts_section_idx
    on customer_record_lock_conflicts (company_name, customer_section, created_at desc);
