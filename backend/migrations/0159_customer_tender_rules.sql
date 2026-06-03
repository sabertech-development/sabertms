create table if not exists customer_tender_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    manual_tender_enabled boolean not null default true,
    edi_tender_enabled boolean not null default false,
    auto_accept_enabled boolean not null default false,
    auto_accept_rules text,
    reject_rules text,
    required_reference_types text[] not null default '{}',
    appointment_requirements text,
    tender_timeout_sla_minutes integer,
    tender_failure_queue text,
    edi_tenders_integration_enabled boolean not null default true,
    loads_integration_enabled boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists idx_customer_tender_rules_edi
    on customer_tender_rules (company_name, edi_tender_enabled, edi_tenders_integration_enabled);

create index if not exists idx_customer_tender_rules_loads
    on customer_tender_rules (company_name, loads_integration_enabled);
