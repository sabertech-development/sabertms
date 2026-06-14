create table if not exists dashboard_escalations (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    escalation_type text not null,
    reason text not null,
    target_manager_user_id uuid,
    target_manager_email text,
    severity text not null default 'high',
    due_at timestamptz,
    current_owner_email text,
    audit_reference text,
    state text not null default 'open',
    created_at timestamptz not null default now(),
    resolved_at timestamptz,
    resolved_by_user_id uuid,
    resolution_note text
);

alter table dashboard_escalations add column if not exists target_manager_user_id uuid;
alter table dashboard_escalations add column if not exists target_manager_email text;
alter table dashboard_escalations add column if not exists due_at timestamptz;
alter table dashboard_escalations add column if not exists current_owner_email text;
alter table dashboard_escalations add column if not exists audit_reference text;
alter table dashboard_escalations add column if not exists state text not null default 'open';
alter table dashboard_escalations add column if not exists created_at timestamptz not null default now();
alter table dashboard_escalations add column if not exists resolved_at timestamptz;
alter table dashboard_escalations add column if not exists resolved_by_user_id uuid;
alter table dashboard_escalations add column if not exists resolution_note text;

create table if not exists dashboard_shift_handoffs (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    next_shift_owner_user_id uuid,
    next_shift_owner_email text,
    handoff_at timestamptz not null default now(),
    notes text not null default '',
    unresolved_risk_acceptance boolean not null default true,
    manager_signoff boolean not null default true,
    blockers jsonb not null default '[]'::jsonb,
    stale_work jsonb not null default '[]'::jsonb,
    owner_changes jsonb not null default '[]'::jsonb,
    open_exceptions jsonb not null default '[]'::jsonb,
    failed_integrations jsonb not null default '[]'::jsonb,
    created_at timestamptz not null default now()
);

alter table dashboard_shift_handoffs add column if not exists next_shift_owner_user_id uuid;
alter table dashboard_shift_handoffs add column if not exists next_shift_owner_email text;
alter table dashboard_shift_handoffs add column if not exists handoff_at timestamptz not null default now();
alter table dashboard_shift_handoffs add column if not exists notes text not null default '';
alter table dashboard_shift_handoffs add column if not exists unresolved_risk_acceptance boolean not null default true;
alter table dashboard_shift_handoffs add column if not exists manager_signoff boolean not null default true;
alter table dashboard_shift_handoffs add column if not exists blockers jsonb not null default '[]'::jsonb;
alter table dashboard_shift_handoffs add column if not exists stale_work jsonb not null default '[]'::jsonb;
alter table dashboard_shift_handoffs add column if not exists owner_changes jsonb not null default '[]'::jsonb;
alter table dashboard_shift_handoffs add column if not exists open_exceptions jsonb not null default '[]'::jsonb;
alter table dashboard_shift_handoffs add column if not exists failed_integrations jsonb not null default '[]'::jsonb;
alter table dashboard_shift_handoffs add column if not exists created_at timestamptz not null default now();

create table if not exists dashboard_alert_rules (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid,
    rule_type text not null,
    scope text not null default 'company',
    threshold integer not null default 1,
    schedule text not null default 'hourly',
    enabled boolean not null default true,
    notification_target text,
    last_evaluated_at timestamptz,
    last_result_count integer not null default 0,
    last_result_state text not null default 'pending',
    next_run_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table dashboard_alert_rules add column if not exists owner_user_id uuid;
alter table dashboard_alert_rules add column if not exists scope text not null default 'company';
alter table dashboard_alert_rules add column if not exists threshold integer not null default 1;
alter table dashboard_alert_rules add column if not exists schedule text not null default 'hourly';
alter table dashboard_alert_rules add column if not exists enabled boolean not null default true;
alter table dashboard_alert_rules add column if not exists notification_target text;
alter table dashboard_alert_rules add column if not exists last_evaluated_at timestamptz;
alter table dashboard_alert_rules add column if not exists last_result_count integer not null default 0;
alter table dashboard_alert_rules add column if not exists last_result_state text not null default 'pending';
alter table dashboard_alert_rules add column if not exists next_run_at timestamptz;
alter table dashboard_alert_rules add column if not exists created_at timestamptz not null default now();
alter table dashboard_alert_rules add column if not exists updated_at timestamptz not null default now();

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

alter table dashboard_action_outcomes add column if not exists source_record_kind text;
alter table dashboard_action_outcomes add column if not exists source_record_id uuid;
alter table dashboard_action_outcomes add column if not exists actor_user_id uuid;
alter table dashboard_action_outcomes add column if not exists actor_email text;
alter table dashboard_action_outcomes add column if not exists affected_count integer not null default 0;
alter table dashboard_action_outcomes add column if not exists skipped_count integer not null default 0;
alter table dashboard_action_outcomes add column if not exists failed_count integer not null default 0;
alter table dashboard_action_outcomes add column if not exists reason text;
alter table dashboard_action_outcomes add column if not exists correlation_id text;
alter table dashboard_action_outcomes add column if not exists audit_reference text not null default 'search_audit_log';
alter table dashboard_action_outcomes add column if not exists created_at timestamptz not null default now();

create table if not exists dashboard_pinned_critical_work (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    reason text not null,
    owner_user_id uuid,
    owner_email text,
    expires_at timestamptz,
    audit_reference text,
    created_by_user_id uuid,
    created_at timestamptz not null default now(),
    removed_at timestamptz,
    removed_by_user_id uuid,
    remove_reason text
);

alter table dashboard_pinned_critical_work add column if not exists owner_user_id uuid;
alter table dashboard_pinned_critical_work add column if not exists owner_email text;
alter table dashboard_pinned_critical_work add column if not exists expires_at timestamptz;
alter table dashboard_pinned_critical_work add column if not exists audit_reference text;
alter table dashboard_pinned_critical_work add column if not exists created_by_user_id uuid;
alter table dashboard_pinned_critical_work add column if not exists created_at timestamptz not null default now();
alter table dashboard_pinned_critical_work add column if not exists removed_at timestamptz;
alter table dashboard_pinned_critical_work add column if not exists removed_by_user_id uuid;
alter table dashboard_pinned_critical_work add column if not exists remove_reason text;

create table if not exists dashboard_exception_root_causes (
    id uuid primary key,
    company_name text not null,
    exception_id uuid not null,
    root_cause text not null,
    notes text,
    owner_user_id uuid,
    owner_email text,
    audit_reference text,
    created_at timestamptz not null default now(),
    superseded_at timestamptz
);

alter table dashboard_exception_root_causes add column if not exists notes text;
alter table dashboard_exception_root_causes add column if not exists owner_user_id uuid;
alter table dashboard_exception_root_causes add column if not exists owner_email text;
alter table dashboard_exception_root_causes add column if not exists audit_reference text;
alter table dashboard_exception_root_causes add column if not exists created_at timestamptz not null default now();
alter table dashboard_exception_root_causes add column if not exists superseded_at timestamptz;

create table if not exists dashboard_manager_notes (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    body text not null,
    author_user_id uuid,
    author_email text,
    visibility text not null default 'internal',
    redacted boolean not null default false,
    redaction_reason text,
    edited_by_user_id uuid,
    redacted_by_user_id uuid,
    audit_reference text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table dashboard_manager_notes add column if not exists author_user_id uuid;
alter table dashboard_manager_notes add column if not exists author_email text;
alter table dashboard_manager_notes add column if not exists visibility text not null default 'internal';
alter table dashboard_manager_notes add column if not exists redacted boolean not null default false;
alter table dashboard_manager_notes add column if not exists redaction_reason text;
alter table dashboard_manager_notes add column if not exists edited_by_user_id uuid;
alter table dashboard_manager_notes add column if not exists redacted_by_user_id uuid;
alter table dashboard_manager_notes add column if not exists audit_reference text;
alter table dashboard_manager_notes add column if not exists created_at timestamptz not null default now();
alter table dashboard_manager_notes add column if not exists updated_at timestamptz not null default now();
