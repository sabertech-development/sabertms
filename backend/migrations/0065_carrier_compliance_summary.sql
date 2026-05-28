create table if not exists carrier_compliance (
    carrier_id uuid primary key references carriers(id) on delete cascade,
    company_name text not null,
    authority_status text,
    safety_rating text,
    fmcsa_snapshot_date date,
    insurance_expiration date,
    cargo_insurance text,
    auto_liability text,
    general_liability text,
    w9_on_file boolean not null default false,
    carrier_agreement_on_file boolean not null default false,
    hazmat_certification text,
    customer_specific_requirements text,
    compliance_hold_reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists carrier_compliance_company_idx
    on carrier_compliance(company_name, carrier_id);
