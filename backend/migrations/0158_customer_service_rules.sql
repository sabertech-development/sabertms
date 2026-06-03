create table if not exists customer_service_rules (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    check_call_frequency_minutes integer,
    customer_update_sla_minutes integer,
    tracking_visibility_required boolean not null default false,
    late_pickup_escalation_minutes integer,
    late_delivery_escalation_minutes integer,
    document_turnaround_sla_hours integer,
    tender_response_sla_minutes integer,
    after_hours_handling text,
    tracking_integration_enabled boolean not null default true,
    tasks_integration_enabled boolean not null default true,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (company_name, customer_id)
);

create index if not exists idx_customer_service_rules_tracking
    on customer_service_rules (company_name, tracking_integration_enabled, tracking_visibility_required);

create index if not exists idx_customer_service_rules_tasks
    on customer_service_rules (company_name, tasks_integration_enabled);
