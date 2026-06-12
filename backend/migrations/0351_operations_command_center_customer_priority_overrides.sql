create table if not exists operations_command_center_customer_priority_overrides (
    id uuid primary key,
    company_name text not null,
    item_id text,
    customer text not null,
    priority text not null,
    expires_at timestamptz not null,
    owner text not null,
    reason text not null,
    audit_reference text not null,
    active boolean not null default true,
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_command_center_customer_priority_overrides_priority_chk
        check (priority in ('low', 'standard', 'priority', 'critical')),
    constraint operations_command_center_customer_priority_overrides_scope_chk
        check (coalesce(nullif(trim(item_id), ''), nullif(trim(customer), '')) is not null)
);

create index if not exists operations_command_center_customer_priority_overrides_scope_idx
    on operations_command_center_customer_priority_overrides (
        company_name,
        active,
        customer,
        item_id,
        expires_at
    );

create index if not exists operations_command_center_customer_priority_overrides_expiry_idx
    on operations_command_center_customer_priority_overrides (
        company_name,
        active,
        expires_at
    );
