alter table document_links
    drop constraint if exists document_links_record_type_check;

alter table document_links
    add constraint document_links_record_type_check check (
        linked_record_type in (
            'load',
            'carrier',
            'customer',
            'task',
            'invoice',
            'claim',
            'tracking_event'
        )
    );
