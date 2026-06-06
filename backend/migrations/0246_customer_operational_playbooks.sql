create table if not exists customer_operational_playbooks (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    dispatch_instructions text,
    escalation_rules text,
    after_hours_process text,
    facility_quirks text,
    document_process text,
    billing_process text,
    exception_handling text,
    sensitive_instructions text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_operational_playbooks_customer_unique unique (company_name, customer_id)
);

create index if not exists customer_operational_playbooks_lookup_idx
    on customer_operational_playbooks (company_name, customer_id);
