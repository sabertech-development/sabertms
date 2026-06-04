alter table operations_export_events
    drop constraint if exists operations_export_events_format_ck,
    add constraint operations_export_events_format_ck
        check (format in ('json', 'csv', 'excel'));
