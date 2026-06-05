create table if not exists customer_carrier_compliance_requirements (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    requirement_type text not null,
    requirement_key text not null,
    requirement_label text not null,
    required boolean not null default true,
    block_assignment boolean not null default true,
    carrier_id uuid references carriers(id) on delete set null,
    document_id uuid references documents(id) on delete set null,
    equipment_type text,
    certification_type text,
    effective_date date,
    expiration_date date,
    override_allowed boolean not null default false,
    override_reason text,
    blocker_message text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_carrier_compliance_requirements_company_customer_key_unique
        unique (company_name, customer_id, requirement_type, requirement_key),
    constraint customer_carrier_compliance_requirements_type_check
        check (requirement_type in (
            'onboarding',
            'safety',
            'document',
            'equipment',
            'certification'
        )),
    constraint customer_carrier_compliance_requirements_label_check
        check (length(trim(requirement_label)) > 0),
    constraint customer_carrier_compliance_requirements_override_reason_check
        check (not override_allowed or nullif(trim(coalesce(override_reason, '')), '') is not null),
    constraint customer_carrier_compliance_requirements_date_range_check
        check (expiration_date is null or effective_date is null or expiration_date >= effective_date)
);

create index if not exists idx_customer_carrier_compliance_requirements_customer
    on customer_carrier_compliance_requirements (company_name, customer_id);

create index if not exists idx_customer_carrier_compliance_requirements_assignment
    on customer_carrier_compliance_requirements (company_name, customer_id, requirement_type, requirement_key)
    where required and block_assignment;

create index if not exists idx_customer_carrier_compliance_requirements_carrier
    on customer_carrier_compliance_requirements (company_name, carrier_id)
    where carrier_id is not null;

create index if not exists idx_customer_carrier_compliance_requirements_document
    on customer_carrier_compliance_requirements (company_name, document_id)
    where document_id is not null;
