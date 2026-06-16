create table if not exists task_automation_kill_switches (
    company_name text not null,
    scope text not null,
    auto_created_tasks_enabled boolean not null default true,
    escalation_automation_enabled boolean not null default true,
    recurrence_generation_enabled boolean not null default true,
    webhook_publishing_enabled boolean not null default true,
    notification_automation_enabled boolean not null default true,
    reason text,
    updated_by_user_id uuid,
    updated_at timestamptz not null default now(),
    constraint task_automation_kill_switches_scope_check
        check (scope in ('company', 'system')),
    constraint task_automation_kill_switches_reason_length
        check (reason is null or length(reason) <= 160),
    primary key (company_name, scope)
);

create index if not exists task_automation_kill_switches_scope_idx
    on task_automation_kill_switches (scope, company_name);

create index if not exists task_automation_kill_switches_updated_idx
    on task_automation_kill_switches (updated_at desc);
