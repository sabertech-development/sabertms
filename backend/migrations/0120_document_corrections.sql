create table if not exists document_corrections (
    company_name text not null,
    original_document_id uuid not null references documents(id) on delete cascade,
    original_status text not null,
    corrected_version_id uuid not null references document_versions(id) on delete restrict,
    correction_request_id uuid references document_requests(id) on delete set null,
    reason text not null,
    supplied_by text not null,
    original_preserved boolean not null default true,
    correction_state text not null default 'corrected',
    recorded_by_email text not null,
    recorded_at timestamptz not null default now(),
    primary key (company_name, original_document_id),
    constraint document_corrections_original_status_check
        check (original_status in ('rejected', 'correction_requested')),
    constraint document_corrections_state_check
        check (correction_state in ('corrected')),
    constraint document_corrections_original_preserved_check
        check (original_preserved = true)
);

create index if not exists idx_document_corrections_company_version
    on document_corrections (company_name, corrected_version_id);

create index if not exists idx_document_corrections_company_request
    on document_corrections (company_name, correction_request_id)
    where correction_request_id is not null;
