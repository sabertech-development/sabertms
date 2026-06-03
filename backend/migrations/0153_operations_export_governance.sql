alter table operations_export_events
    add column if not exists selected_records jsonb not null default '[]'::jsonb,
    add column if not exists redaction_profile text not null default 'operations_standard_redacted',
    add column if not exists retention_class text not null default 'operations_export_metadata_3_years',
    add column if not exists download_expires_at timestamptz not null default (now() + interval '24 hours');

alter table operations_export_events
    drop constraint if exists operations_export_events_redaction_profile_ck,
    add constraint operations_export_events_redaction_profile_ck
        check (redaction_profile in ('operations_full_internal', 'operations_standard_redacted'));

alter table operations_export_events
    drop constraint if exists operations_export_events_retention_class_ck,
    add constraint operations_export_events_retention_class_ck
        check (retention_class = 'operations_export_metadata_3_years');
