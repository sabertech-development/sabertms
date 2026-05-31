create table if not exists document_compliance_handoffs (
    id uuid primary key,
    company_name text not null,
    entity_type text not null,
    entity_id uuid not null,
    handoff_state text not null,
    required_document_types jsonb not null default '[]'::jsonb,
    missing_required_types jsonb not null default '[]'::jsonb,
    reason text,
    handed_off_by_user_id uuid references users(id) on delete set null,
    handed_off_by_email text not null,
    created_at timestamptz not null default now(),
    constraint document_compliance_handoff_entity_check check (
        entity_type in ('carrier', 'customer')
    ),
    constraint document_compliance_handoff_state_check check (
        handoff_state in ('approved', 'expiring', 'expired', 'missing')
    )
);

create table if not exists document_compliance_handoff_items (
    id uuid primary key,
    company_name text not null,
    handoff_id uuid not null references document_compliance_handoffs(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    document_type text not null,
    document_status text not null,
    compliance_state text not null,
    expiration_status text,
    created_at timestamptz not null default now(),
    unique(company_name, handoff_id, document_id),
    constraint document_compliance_handoff_item_state_check check (
        compliance_state in ('approved', 'expiring', 'expired', 'missing', 'rejected')
    )
);

create index if not exists document_compliance_handoffs_company_entity_idx
    on document_compliance_handoffs(company_name, entity_type, entity_id, created_at desc, id);

create index if not exists document_compliance_handoffs_company_state_idx
    on document_compliance_handoffs(company_name, handoff_state, created_at desc, id);

create index if not exists document_compliance_handoff_items_company_document_idx
    on document_compliance_handoff_items(company_name, document_id, created_at desc);
