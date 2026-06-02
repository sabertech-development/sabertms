create table if not exists operations_export_events (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    user_id uuid not null,
    user_email text not null,
    dataset text not null,
    format text not null,
    row_count integer not null,
    filters jsonb not null default '{}'::jsonb,
    redaction_state text not null,
    reason text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    constraint operations_export_events_dataset_ck
        check (dataset in ('command_center', 'exceptions', 'data_quality')),
    constraint operations_export_events_format_ck
        check (format in ('json', 'csv')),
    constraint operations_export_events_row_count_ck
        check (row_count >= 0),
    constraint operations_export_events_redaction_state_ck
        check (redaction_state in ('visible', 'redacted')),
    constraint operations_export_events_reason_nonempty_ck
        check (length(trim(reason)) > 0)
);

create index if not exists operations_export_events_company_created_idx
    on operations_export_events (company_name, created_at desc);

create index if not exists operations_export_events_company_user_created_idx
    on operations_export_events (company_name, user_id, created_at desc);

create index if not exists operations_export_events_company_dataset_created_idx
    on operations_export_events (company_name, dataset, created_at desc);
