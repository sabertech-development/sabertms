-- Customer facility appointment scheduling integration.

create table if not exists customer_facility_appointment_scheduling (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    scheduling_provider text not null,
    credentials_reference text,
    scheduling_rules jsonb not null default '{}'::jsonb,
    enabled boolean not null default false,
    links_to_loads boolean not null default true,
    links_to_tracking boolean not null default true,
    last_failure_reason text,
    last_failure_at timestamptz,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_facility_appointment_scheduling_provider_check check (
        scheduling_provider in ('none', 'email', 'portal', 'edi', 'api', 'facility_managed', 'customer_managed')
    ),
    constraint customer_facility_appointment_scheduling_rules_json check (
        jsonb_typeof(scheduling_rules) = 'object'
    ),
    constraint customer_facility_appointment_scheduling_credentials_safe check (
        credentials_reference is null
        or (
            credentials_reference !~* '(password=|passwd=|token=|secret=|api_key=|apikey=|client_secret=|username:|login:)'
            and credentials_reference !~ '[[:space:]]'
        )
    )
);

create unique index if not exists customer_facility_appointment_scheduling_customer_unique
    on customer_facility_appointment_scheduling(company_name, customer_id);

create index if not exists idx_customer_facility_appointment_scheduling_customer
    on customer_facility_appointment_scheduling(company_name, customer_id, updated_at desc);

create index if not exists idx_customer_facility_appointment_scheduling_enabled
    on customer_facility_appointment_scheduling(company_name, enabled, updated_at desc);
