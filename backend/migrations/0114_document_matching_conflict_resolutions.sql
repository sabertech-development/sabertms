create table if not exists document_matching_conflict_resolutions (
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    selected_record_type text not null,
    selected_record_id uuid not null,
    reason text not null,
    candidates jsonb not null default '[]'::jsonb,
    conflict_state text not null default 'resolved',
    resolved_by_email text not null,
    resolved_at timestamptz not null default now(),
    primary key (company_name, document_id),
    constraint document_matching_conflict_record_type_check
        check (selected_record_type in ('load', 'carrier', 'customer', 'invoice', 'claim')),
    constraint document_matching_conflict_state_check
        check (conflict_state in ('resolved'))
);

create index if not exists idx_document_matching_conflict_company_record
    on document_matching_conflict_resolutions (company_name, selected_record_type, selected_record_id);

create index if not exists idx_document_matching_conflict_company_resolved
    on document_matching_conflict_resolutions (company_name, resolved_at desc);
