create table if not exists operations_sla_rules (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    customer text,
    carrier text,
    lane text,
    service_type text,
    module text not null,
    priority text,
    timer_kind text not null,
    threshold_minutes integer not null,
    business_calendar text not null default 'us_operations',
    active boolean not null default true,
    created_by uuid,
    updated_by uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_sla_rules_threshold_positive check (threshold_minutes > 0)
);

create index if not exists operations_sla_rules_company_match_idx
    on operations_sla_rules (
        company_name,
        module,
        timer_kind,
        customer,
        carrier,
        lane,
        service_type,
        priority
    )
    where active = true;

create index if not exists operations_sla_rules_company_updated_idx
    on operations_sla_rules (company_name, updated_at desc, id desc);

create table if not exists operations_sla_rule_audit_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    rule_id uuid not null references operations_sla_rules(id) on delete cascade,
    actor_id uuid not null,
    actor_email text not null,
    operation text not null,
    route text not null,
    reason text,
    before_rule jsonb,
    after_rule jsonb,
    correlation_id text,
    created_at timestamptz not null default now()
);

create index if not exists operations_sla_rule_audit_events_company_rule_idx
    on operations_sla_rule_audit_events (company_name, rule_id, created_at desc);

create index if not exists operations_sla_rule_audit_events_correlation_idx
    on operations_sla_rule_audit_events (correlation_id)
    where correlation_id is not null;
