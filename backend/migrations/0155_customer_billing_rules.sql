create table if not exists customer_billing_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null,
    payment_terms text,
    invoice_delivery_method text,
    billing_contact text,
    po_reference_required boolean not null default false,
    reference_requirements text,
    invoice_backup_requirements text,
    consolidated_invoicing boolean not null default false,
    dispute_rules text,
    accessorial_approval_required boolean not null default false,
    accessorial_approval_rules text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists customer_billing_rules_company_idx
    on customer_billing_rules (company_name, customer_id);

create index if not exists customer_billing_rules_invoice_delivery_idx
    on customer_billing_rules (company_name, invoice_delivery_method)
    where invoice_delivery_method is not null;
