create table if not exists document_retention_policies (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    retention_class text not null,
    retention_until date not null,
    legal_hold boolean not null default false,
    purge_allowed boolean not null default false,
    purge_block_reason text,
    policy_reason text,
    updated_by_user_id uuid references users(id) on delete set null,
    updated_by_email text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_retention_class_check check (
        retention_class in ('standard', 'financial', 'compliance', 'tax', 'claim', 'custom')
    )
);

create unique index if not exists document_retention_policies_document_idx
    on document_retention_policies(company_name, document_id);

create index if not exists document_retention_policies_until_idx
    on document_retention_policies(company_name, retention_until, purge_allowed);

create index if not exists document_retention_policies_hold_idx
    on document_retention_policies(company_name, legal_hold)
    where legal_hold = true;
