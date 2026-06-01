create table if not exists document_storage_lifecycle_transitions (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    current_storage_class text not null,
    target_storage_class text not null,
    access_state text not null,
    lifecycle_state text not null,
    retention_class text not null,
    retention_until date not null,
    legal_hold boolean not null default false,
    transition_reason text not null,
    transitioned_by_email text not null,
    transitioned_at timestamptz not null default now(),
    constraint document_storage_lifecycle_class_check
        check (
            current_storage_class in ('standard', 'standard_ia', 'archive', 'deep_archive')
            and target_storage_class in ('standard', 'standard_ia', 'archive', 'deep_archive')
        ),
    constraint document_storage_lifecycle_access_check
        check (access_state in ('online', 'restore_required', 'delayed_restore_required')),
    constraint document_storage_lifecycle_state_check
        check (lifecycle_state in ('transition_recorded')),
    constraint document_storage_lifecycle_no_hold_check
        check (legal_hold = false)
);

create index if not exists idx_document_storage_lifecycle_document
    on document_storage_lifecycle_transitions (company_name, document_id, transitioned_at desc);

create index if not exists idx_document_storage_lifecycle_class
    on document_storage_lifecycle_transitions (company_name, target_storage_class, transitioned_at desc);
