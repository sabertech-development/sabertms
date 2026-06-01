create table if not exists document_legacy_import_batches (
    id uuid primary key,
    company_name text not null,
    migration_batch_id text not null,
    source_system text not null,
    import_state text not null,
    requested_count integer not null,
    imported_count integer not null default 0,
    duplicate_count integer not null default 0,
    failed_count integer not null default 0,
    created_by_email text not null,
    created_at timestamptz not null default now(),
    constraint document_legacy_import_batches_state_check
        check (import_state in ('completed', 'completed_with_errors')),
    constraint document_legacy_import_batches_count_check
        check (
            requested_count >= 0
            and imported_count >= 0
            and duplicate_count >= 0
            and failed_count >= 0
        ),
    constraint document_legacy_import_batches_unique
        unique (company_name, migration_batch_id)
);

create table if not exists document_legacy_import_items (
    id uuid primary key,
    company_name text not null,
    batch_id uuid not null references document_legacy_import_batches(id) on delete cascade,
    source_system text not null,
    source_document_ref text not null,
    source_object_ref text not null,
    document_id uuid references documents(id) on delete set null,
    linked_record_type text not null,
    linked_record_id uuid not null,
    document_type text not null,
    file_hash text,
    import_status text not null,
    failure_code text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint document_legacy_import_items_status_check
        check (import_status in ('imported', 'duplicate_skipped', 'failed')),
    constraint document_legacy_import_items_record_type_check
        check (linked_record_type in ('load', 'task', 'invoice', 'claim', 'tracking_event')),
    constraint document_legacy_import_items_failure_check
        check (
            (import_status = 'failed' and failure_code is not null)
            or (import_status <> 'failed' and failure_code is null)
        )
);

create unique index if not exists idx_document_legacy_import_items_source_document
    on document_legacy_import_items (company_name, source_system, source_document_ref)
    where import_status = 'imported';

create unique index if not exists idx_document_legacy_import_items_source_object
    on document_legacy_import_items (company_name, source_system, source_object_ref)
    where import_status = 'imported';

create index if not exists idx_document_legacy_import_items_batch
    on document_legacy_import_items (company_name, batch_id, created_at asc);

create index if not exists idx_document_legacy_import_batches_company_created
    on document_legacy_import_batches (company_name, created_at desc);
