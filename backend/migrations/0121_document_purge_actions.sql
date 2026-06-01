create table if not exists document_purge_actions (
    company_name text not null,
    document_id uuid not null,
    purge_state text not null,
    block_reason text,
    retention_class text not null,
    retention_until date not null,
    legal_hold boolean not null default false,
    reason text not null,
    purged_by_email text not null,
    purged_at timestamptz not null default now(),
    constraint document_purge_actions_state_check
        check (purge_state in ('purged', 'blocked')),
    primary key (company_name, document_id)
);

create index if not exists idx_document_purge_actions_company_purged_at
    on document_purge_actions (company_name, purged_at desc);
