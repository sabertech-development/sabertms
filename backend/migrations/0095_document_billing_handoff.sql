create table if not exists document_billing_handoffs (
    id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id) on delete cascade,
    invoice_id uuid references invoices(id) on delete set null,
    handoff_state text not null,
    required_document_types jsonb not null default '[]'::jsonb,
    reason text,
    handed_off_by_user_id uuid references users(id) on delete set null,
    handed_off_by_email text not null,
    created_at timestamptz not null default now(),
    constraint document_billing_handoff_state_check check (
        handoff_state in ('ready', 'blocked')
    )
);

create table if not exists document_billing_handoff_items (
    id uuid primary key,
    company_name text not null,
    handoff_id uuid not null references document_billing_handoffs(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    document_type text not null,
    document_status text not null,
    created_at timestamptz not null default now(),
    unique(company_name, handoff_id, document_id)
);

create index if not exists document_billing_handoffs_company_load_idx
    on document_billing_handoffs(company_name, load_id, created_at desc, id);

create index if not exists document_billing_handoffs_company_invoice_idx
    on document_billing_handoffs(company_name, invoice_id, created_at desc, id)
    where invoice_id is not null;

create index if not exists document_billing_handoff_items_company_document_idx
    on document_billing_handoff_items(company_name, document_id, created_at desc);
