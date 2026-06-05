-- Customer claims workflow.
--
-- Stores tenant-scoped customer claim records linked to customers and optional
-- operational records. Claim amount is financial and must be permission-gated
-- by API responses and mutations.

create table if not exists customer_claims (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    load_id uuid references loads(id) on delete set null,
    document_id uuid references documents(id) on delete set null,
    invoice_id uuid references invoices(id) on delete set null,
    task_id uuid references tasks(id) on delete set null,
    claim_number text not null,
    status text not null,
    owner text,
    amount numeric(12, 2),
    due_date date,
    cause text,
    resolution text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_claims_status_check check (
        status in (
            'open',
            'investigating',
            'filed',
            'carrier_review',
            'customer_review',
            'approved',
            'denied',
            'paid',
            'closed'
        )
    ),
    constraint customer_claims_amount_check check (amount is null or amount >= 0),
    constraint customer_claims_claim_number_not_blank check (btrim(claim_number) <> '')
);

create unique index if not exists customer_claims_company_customer_number_idx
    on customer_claims(company_name, customer_id, lower(claim_number));

create index if not exists customer_claims_company_customer_status_idx
    on customer_claims(company_name, customer_id, status, due_date nulls last);

create index if not exists customer_claims_load_idx
    on customer_claims(load_id) where load_id is not null;

create index if not exists customer_claims_document_idx
    on customer_claims(document_id) where document_id is not null;

create index if not exists customer_claims_invoice_idx
    on customer_claims(invoice_id) where invoice_id is not null;

create index if not exists customer_claims_task_idx
    on customer_claims(task_id) where task_id is not null;
