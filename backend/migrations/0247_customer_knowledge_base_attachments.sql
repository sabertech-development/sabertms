create table if not exists customer_knowledge_base_attachments (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    document_id uuid not null references documents(id) on delete restrict,
    attachment_type text not null,
    label text,
    notes text,
    sensitive boolean not null default false,
    linked_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_knowledge_base_attachments_type_check check (
        attachment_type in (
            'sop',
            'contract',
            'routing_guide',
            'onboarding_doc',
            'compliance_doc',
            'customer_instruction',
            'other'
        )
    )
);

create unique index if not exists customer_knowledge_base_attachments_unique
    on customer_knowledge_base_attachments (company_name, customer_id, document_id);

create index if not exists customer_knowledge_base_attachments_customer_idx
    on customer_knowledge_base_attachments (company_name, customer_id, attachment_type, updated_at desc);

create index if not exists customer_knowledge_base_attachments_document_idx
    on customer_knowledge_base_attachments (company_name, document_id, updated_at desc);
