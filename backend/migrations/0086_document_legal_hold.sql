create table if not exists document_legal_holds (
    id uuid primary key,
    company_name text not null,
    document_id uuid not null references documents(id) on delete cascade,
    legal_hold boolean not null default false,
    reason text,
    release_reason text,
    hold_type text not null default 'legal',
    updated_by_user_id uuid references users(id) on delete set null,
    updated_by_email text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint document_legal_hold_type_check check (
        hold_type in ('legal', 'audit', 'claim', 'billing', 'customer_dispute')
    ),
    constraint document_legal_hold_reason_check check (
        (legal_hold = true and reason is not null and btrim(reason) <> '')
        or (legal_hold = false and release_reason is not null and btrim(release_reason) <> '')
    )
);

create unique index if not exists document_legal_holds_document_idx
    on document_legal_holds(company_name, document_id);

create index if not exists document_legal_holds_active_idx
    on document_legal_holds(company_name, legal_hold, hold_type)
    where legal_hold = true;
