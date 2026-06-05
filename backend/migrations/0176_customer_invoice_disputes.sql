-- Customer invoice dispute workflow.
--
-- Stores tenant-scoped invoice dispute records linked to customers and optional
-- invoice/task records. Dispute amount is financial and must be permission-gated
-- by API responses and mutations.

create table if not exists customer_invoice_disputes (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    invoice_id uuid references invoices(id) on delete set null,
    task_id uuid references tasks(id) on delete set null,
    dispute_number text not null,
    dispute_reason text not null,
    owner text,
    amount numeric(12, 2),
    status text not null,
    due_date date,
    required_document_types text[] not null default '{}'::text[],
    resolution text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_invoice_disputes_status_check check (
        status in (
            'open',
            'researching',
            'waiting_documents',
            'submitted',
            'customer_review',
            'approved',
            'denied',
            'resolved',
            'closed'
        )
    ),
    constraint customer_invoice_disputes_amount_check check (amount is null or amount >= 0),
    constraint customer_invoice_disputes_number_not_blank check (btrim(dispute_number) <> ''),
    constraint customer_invoice_disputes_reason_not_blank check (btrim(dispute_reason) <> '')
);

create unique index if not exists customer_invoice_disputes_company_customer_number_idx
    on customer_invoice_disputes(company_name, customer_id, lower(dispute_number));

create index if not exists customer_invoice_disputes_company_customer_status_idx
    on customer_invoice_disputes(company_name, customer_id, status, due_date nulls last);

create index if not exists customer_invoice_disputes_invoice_idx
    on customer_invoice_disputes(invoice_id) where invoice_id is not null;

create index if not exists customer_invoice_disputes_task_idx
    on customer_invoice_disputes(task_id) where task_id is not null;
