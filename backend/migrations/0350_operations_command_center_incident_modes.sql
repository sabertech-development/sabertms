create table if not exists operations_command_center_incident_modes (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    incident_state text not null,
    affected_modules text[] not null,
    severity text not null,
    summary text not null,
    operator_guidance text not null,
    runbook_url text not null,
    owner text not null,
    reason text not null,
    next_update_at timestamptz not null,
    active boolean not null default true,
    created_by uuid not null,
    updated_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_command_center_incident_modes_state_ck
        check (incident_state in ('active', 'monitoring', 'recovered')),
    constraint operations_command_center_incident_modes_severity_ck
        check (severity in ('normal', 'high', 'critical')),
    constraint operations_command_center_incident_modes_modules_ck
        check (cardinality(affected_modules) > 0),
    constraint operations_command_center_incident_modes_runbook_ck
        check (runbook_url like '/runbooks/%')
);

create index if not exists operations_command_center_incident_modes_company_active_idx
    on operations_command_center_incident_modes (company_name, updated_at desc, id desc)
    where active = true;

create index if not exists operations_command_center_incident_modes_company_modules_idx
    on operations_command_center_incident_modes using gin (affected_modules);
