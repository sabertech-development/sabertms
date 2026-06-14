create table if not exists dashboard_alert_rules (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null references users(id),
    owner_email text not null,
    name text not null,
    rule_type text not null,
    scope text not null,
    threshold bigint not null,
    schedule text not null,
    notification_target text not null,
    last_run_at timestamptz,
    next_run_at timestamptz not null,
    result_count bigint,
    result_state text not null default 'pending',
    route_target text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint dashboard_alert_rules_type_check check (
        rule_type in (
            'unassigned_count',
            'late_risk',
            'document_missing',
            'edi_failed',
            'tracking_stale',
            'billing_ready',
            'failed_loadboard_push',
            'owner_overload'
        )
    ),
    constraint dashboard_alert_rules_scope_check check (scope in ('company', 'my_work', 'owner')),
    constraint dashboard_alert_rules_schedule_check check (schedule in ('hourly', 'daily', 'shift')),
    constraint dashboard_alert_rules_threshold_check check (threshold > 0),
    constraint dashboard_alert_rules_result_state_check check (
        result_state in ('pending', 'clear', 'triggered', 'failed', 'restricted')
    )
);

create index if not exists dashboard_alert_rules_company_next_run_idx
    on dashboard_alert_rules (company_name, next_run_at, created_at);

create index if not exists dashboard_alert_rules_company_owner_idx
    on dashboard_alert_rules (company_name, owner_user_id, rule_type);
