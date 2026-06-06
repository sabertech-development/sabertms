create table if not exists customer_data_ownership_labels (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    customer_section text not null,
    accountable_owner_group text not null,
    supporting_owner_groups text[] not null default '{}'::text[],
    task_queue text,
    approval_queue text,
    data_quality_queue text,
    escalation_owner_group text,
    audit_owner_group text,
    notes text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_data_ownership_labels_section_check check (
        customer_section in (
            'profile',
            'contacts',
            'billing_rules',
            'service_rules',
            'locations',
            'contracts',
            'documents',
            'tenders',
            'claims',
            'invoice_disputes',
            'data_quality'
        )
    ),
    constraint customer_data_ownership_labels_owner_check check (
        nullif(trim(accountable_owner_group), '') is not null
    )
);

create unique index if not exists customer_data_ownership_labels_unique
    on customer_data_ownership_labels (company_name, customer_id, customer_section);

create index if not exists customer_data_ownership_labels_customer_idx
    on customer_data_ownership_labels (company_name, customer_id, active);

create index if not exists customer_data_ownership_labels_owner_idx
    on customer_data_ownership_labels (company_name, accountable_owner_group, customer_section);
