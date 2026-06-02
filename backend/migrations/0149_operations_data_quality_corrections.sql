create table if not exists operations_data_quality_corrections (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    issue_id text not null,
    status text not null,
    owner text not null,
    reason text not null,
    updated_by uuid not null,
    updated_by_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint operations_data_quality_corrections_status_ck
        check (status in ('open', 'routed', 'in_progress', 'resolved', 'dismissed')),
    constraint operations_data_quality_corrections_issue_nonempty_ck
        check (length(trim(issue_id)) > 0),
    constraint operations_data_quality_corrections_owner_nonempty_ck
        check (length(trim(owner)) > 0)
);

create unique index if not exists operations_data_quality_corrections_company_issue_uidx
    on operations_data_quality_corrections (company_name, issue_id);

create index if not exists operations_data_quality_corrections_company_status_idx
    on operations_data_quality_corrections (company_name, status, updated_at desc, issue_id);

create index if not exists operations_data_quality_corrections_company_owner_idx
    on operations_data_quality_corrections (company_name, owner, status, updated_at desc);
