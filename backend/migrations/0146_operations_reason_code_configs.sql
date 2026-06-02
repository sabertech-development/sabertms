create table if not exists operations_reason_code_configs (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    code text not null,
    label text not null,
    module text not null,
    action text not null,
    next_action text not null,
    severity text not null,
    sla_impact text not null,
    approval_state text not null default 'pending',
    active boolean not null default true,
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_reason_code_approval_state_ck
        check (approval_state in ('pending', 'approved', 'rejected')),
    constraint operations_reason_code_severity_ck
        check (severity in ('normal', 'high', 'critical')),
    constraint operations_reason_code_action_ck
        check (action in ('created', 'updated', 'assigned', 'escalated', 'resolved', 'reopened', 'suppressed', 'closed'))
);

create unique index if not exists operations_reason_code_configs_company_key_idx
    on operations_reason_code_configs (company_name, module, action, code);

create index if not exists operations_reason_code_configs_company_module_idx
    on operations_reason_code_configs (company_name, module, action, active, approval_state);
