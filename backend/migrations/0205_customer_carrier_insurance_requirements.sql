create table if not exists customer_carrier_insurance_requirements (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    coverage_type text not null,
    minimum_coverage_amount numeric,
    currency text not null default 'USD',
    required boolean not null default true,
    validate_before_assignment boolean not null default true,
    effective_date date,
    expiration_date date,
    blocker_message text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_carrier_insurance_requirements_company_customer_coverage_unique
        unique (company_name, customer_id, coverage_type),
    constraint customer_carrier_insurance_requirements_coverage_type_check
        check (coverage_type in (
            'auto_liability',
            'cargo',
            'general_liability',
            'trailer_interchange',
            'workers_comp',
            'hazmat',
            'custom'
        )),
    constraint customer_carrier_insurance_requirements_amount_check
        check (minimum_coverage_amount is null or minimum_coverage_amount >= 0),
    constraint customer_carrier_insurance_requirements_date_range_check
        check (expiration_date is null or effective_date is null or expiration_date >= effective_date)
);

create index if not exists idx_customer_carrier_insurance_requirements_customer
    on customer_carrier_insurance_requirements (company_name, customer_id);

create index if not exists idx_customer_carrier_insurance_requirements_assignment
    on customer_carrier_insurance_requirements (company_name, customer_id, coverage_type)
    where required and validate_before_assignment;

create index if not exists idx_customer_carrier_insurance_requirements_effective
    on customer_carrier_insurance_requirements (company_name, customer_id, effective_date, expiration_date);
