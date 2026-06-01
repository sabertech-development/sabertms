create table if not exists document_observability_events (
    id uuid primary key,
    company_name text not null,
    document_id uuid,
    event_type text not null,
    operation text not null,
    route text,
    failure_code text not null,
    failure_reason text,
    occurrence_count integer not null,
    alert_threshold integer not null,
    alert_state text not null,
    severity text not null,
    structured_log jsonb not null,
    recorded_by_email text not null,
    observed_at timestamptz not null,
    recorded_at timestamptz not null default now(),
    constraint document_observability_events_type_check
        check (event_type in (
            'upload_failure',
            'scan_failure',
            'ocr_failure',
            'preview_error',
            'storage_error',
            'sync_failure',
            'external_share_failure'
        )),
    constraint document_observability_events_alert_state_check
        check (alert_state in ('clear', 'triggered')),
    constraint document_observability_events_severity_check
        check (severity in ('info', 'warning', 'critical')),
    constraint document_observability_events_occurrence_check
        check (occurrence_count between 1 and 10000),
    constraint document_observability_events_threshold_check
        check (alert_threshold >= 1)
);

create index if not exists idx_document_observability_events_company_observed
    on document_observability_events (company_name, observed_at desc);

create index if not exists idx_document_observability_events_alerts
    on document_observability_events (company_name, alert_state, severity, observed_at desc);

create index if not exists idx_document_observability_events_document
    on document_observability_events (company_name, document_id, observed_at desc)
    where document_id is not null;
