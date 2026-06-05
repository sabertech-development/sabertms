-- Location-specific document links layered on the shared Documents library.
-- Rollback: drop location_document_links after exporting location document link metadata; then restore the prior document_links record type check if needed.

alter table document_links
    drop constraint if exists document_links_record_type_check;

alter table document_links
    add constraint document_links_record_type_check check (
        linked_record_type in (
            'load',
            'carrier',
            'customer',
            'shipper',
            'location',
            'task',
            'invoice',
            'claim',
            'tracking_event'
        )
    );

create table if not exists location_document_links (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    document_id uuid not null references documents(id) on delete cascade,
    location_document_type text not null default 'facility_instructions',
    notes text,
    linked_by_user_id uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_document_links_type_check
        check (
            location_document_type in (
                'facility_instructions',
                'routing_guide',
                'security_procedure',
                'dock_map',
                'appointment_instructions',
                'photo',
                'permit',
                'custom'
            )
        )
);

create unique index if not exists location_document_links_unique_idx
    on location_document_links(company_name, location_id, document_id);

create index if not exists location_document_links_location_idx
    on location_document_links(company_name, location_id, location_document_type, updated_at desc);

create index if not exists location_document_links_document_idx
    on location_document_links(company_name, document_id, updated_at desc);
