-- Customer compliance records.
--
-- Stores tenant-scoped customer compliance evidence linked to optional
-- Documents records, including legal hold and retention controls.

create table if not exists customer_compliance_records (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    document_id uuid,
    record_type text not null,
    status text not null default 'missing',
    document_name text,
    requirement_label text not null,
    effective_date date,
    expiration_date date,
    owner text,
    insurance_requirement text,
    data_retention_requirement text,
    legal_hold boolean not null default false,
    missing_required boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_compliance_records_type_check check (record_type in ('w9', 'customer_contract', 'insurance', 'tax_exemption', 'data_retention', 'legal_hold')),
    constraint customer_compliance_records_status_check check (status in ('missing', 'pending', 'active', 'expired', 'waived')),
    constraint customer_compliance_records_date_check check (effective_date is null or expiration_date is null or effective_date <= expiration_date)
);

create index if not exists customer_compliance_records_company_customer_idx
    on customer_compliance_records(company_name, customer_id);

create index if not exists customer_compliance_records_document_idx
    on customer_compliance_records(company_name, document_id);
