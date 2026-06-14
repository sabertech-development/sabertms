create table if not exists dashboard_action_outcomes (
    id uuid primary key,
    company_name text not null,
    source_record_kind text,
    source_record_id uuid,
    action text not null,
    actor_user_id uuid,
    actor_email text,
    result text not null,
    affected_count integer not null default 0,
    skipped_count integer not null default 0,
    failed_count integer not null default 0,
    reason text,
    correlation_id text,
    audit_reference text not null default 'search_audit_log',
    created_at timestamptz not null default now()
);

create index if not exists dashboard_action_outcomes_record_idx
    on dashboard_action_outcomes(company_name, source_record_kind, source_record_id, created_at desc)
    where source_record_kind is not null and source_record_id is not null;

create index if not exists dashboard_action_outcomes_company_created_idx
    on dashboard_action_outcomes(company_name, created_at desc);

