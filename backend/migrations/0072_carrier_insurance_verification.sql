create table if not exists carrier_insurance_policies (
    carrier_id uuid not null references carriers(id) on delete cascade,
    company_name text not null,
    policy_type text not null,
    insurer text,
    policy_number text,
    effective_date date,
    expiration_date date,
    coverage_amount_cents bigint,
    certificate_document_id uuid references documents(id) on delete set null,
    verification_state text not null default 'pending',
    required boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (carrier_id, policy_type),
    constraint carrier_insurance_policy_type_check check (
        policy_type in ('cargo', 'auto_liability', 'general_liability', 'workers_comp')
    ),
    constraint carrier_insurance_verification_state_check check (
        verification_state in ('verified', 'pending', 'missing', 'expired', 'blocked', 'waived')
    ),
    constraint carrier_insurance_coverage_amount_check check (
        coverage_amount_cents is null or coverage_amount_cents >= 0
    )
);

create index if not exists carrier_insurance_policies_company_idx
    on carrier_insurance_policies(company_name, carrier_id);

create index if not exists carrier_insurance_policies_expiration_idx
    on carrier_insurance_policies(company_name, expiration_date, verification_state);
