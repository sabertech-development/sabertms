-- Shipper duplicate detection support.
-- Rollback: drop shipper_duplicate_reviews and remove shippers.external_id only after exporting duplicate review audit evidence.

alter table shippers add column if not exists external_id text;

create index if not exists shippers_company_external_id_idx
    on shippers(company_name, lower(regexp_replace(coalesce(external_id, ''), '[^[:alnum:]]', '', 'g')))
    where nullif(trim(coalesce(external_id, '')), '') is not null;

create index if not exists shippers_company_legal_name_idx
    on shippers(company_name, lower(trim(coalesce(legal_name, name))));

create index if not exists shippers_company_dba_name_idx
    on shippers(company_name, lower(trim(dba_name)))
    where nullif(trim(coalesce(dba_name, '')), '') is not null;

create table if not exists shipper_duplicate_reviews (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null,
    candidate_shipper_id uuid not null,
    action text not null,
    match_fields text[] not null default array[]::text[],
    note text,
    reviewed_by_user_id uuid,
    reviewed_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    constraint shipper_duplicate_reviews_action_chk
        check (action in ('needs_merge_review', 'mark_duplicate', 'not_duplicate', 'dismiss')),
    constraint shipper_duplicate_reviews_not_self_chk
        check (shipper_id <> candidate_shipper_id)
);

create index if not exists shipper_duplicate_reviews_company_shipper_idx
    on shipper_duplicate_reviews(company_name, shipper_id, reviewed_at desc);

create index if not exists shipper_duplicate_reviews_company_candidate_idx
    on shipper_duplicate_reviews(company_name, candidate_shipper_id, reviewed_at desc);
