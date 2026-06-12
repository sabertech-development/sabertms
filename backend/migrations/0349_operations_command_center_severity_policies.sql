create table if not exists operations_command_center_severity_policies (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    version integer not null default 1,
    customer text,
    module text,
    sla_type text,
    revenue_priority text,
    blocker_type text,
    source_route text,
    escalation_rule text,
    severity text not null,
    priority_boost integer not null default 0,
    effective_at timestamptz not null,
    owner text not null,
    reason text not null,
    rollback_note text not null,
    active boolean not null default true,
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_command_center_severity_policy_severity_ck
        check (severity in ('normal', 'high', 'critical')),
    constraint operations_command_center_severity_policy_boost_ck
        check (priority_boost between 0 and 100),
    constraint operations_command_center_severity_policy_version_ck
        check (version > 0)
);

create index if not exists operations_command_center_severity_policies_company_match_idx
    on operations_command_center_severity_policies (
        company_name,
        module,
        customer,
        sla_type,
        revenue_priority,
        blocker_type,
        escalation_rule,
        effective_at desc
    )
    where active = true;

create index if not exists operations_command_center_severity_policies_company_updated_idx
    on operations_command_center_severity_policies (company_name, updated_at desc, id desc);

create table if not exists operations_command_center_severity_policy_versions (
    id uuid primary key default gen_random_uuid(),
    policy_id uuid not null references operations_command_center_severity_policies(id) on delete cascade,
    company_name text not null,
    version integer not null,
    snapshot jsonb not null,
    reason text not null,
    rollback_note text not null,
    actor_id uuid not null,
    actor_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    constraint operations_command_center_severity_policy_versions_version_ck
        check (version > 0)
);

create unique index if not exists operations_command_center_severity_policy_versions_unique_idx
    on operations_command_center_severity_policy_versions (policy_id, version);

create index if not exists operations_command_center_severity_policy_versions_company_idx
    on operations_command_center_severity_policy_versions (company_name, policy_id, created_at desc);
