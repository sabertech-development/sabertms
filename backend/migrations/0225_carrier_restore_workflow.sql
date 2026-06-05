create table if not exists carrier_restore_workflows (
    id uuid primary key default gen_random_uuid(),
    carrier_id uuid not null references carriers(id) on delete cascade,
    company_name text not null,
    previous_status text not null,
    restored_status text not null,
    reason text not null,
    readiness_state text not null,
    assignment_eligible boolean not null,
    assignment_blockers text[] not null default array[]::text[],
    restored_by_user_id uuid,
    restored_by_email text,
    created_at timestamptz not null default now(),
    constraint carrier_restore_workflows_previous_status_check check (
        previous_status in ('inactive', 'blocked', 'do_not_use', 'compliance_hold')
    ),
    constraint carrier_restore_workflows_restored_status_check check (
        restored_status in ('active', 'onboarding', 'inactive')
    ),
    constraint carrier_restore_workflows_reason_check check (btrim(reason) <> ''),
    constraint carrier_restore_workflows_readiness_check check (
        readiness_state in ('eligible', 'blocked')
    )
);

create index if not exists carrier_restore_workflows_company_status_idx
    on carrier_restore_workflows(company_name, previous_status, restored_status, created_at desc);

create index if not exists carrier_restore_workflows_carrier_idx
    on carrier_restore_workflows(company_name, carrier_id, created_at desc);
