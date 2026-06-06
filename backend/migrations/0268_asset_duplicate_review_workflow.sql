-- Asset duplicate review workflow.
-- Rollback: export asset_duplicate_review_records before dropping this table so
-- operator review decisions, match evidence, and no-merge audit state survive.

create table if not exists asset_duplicate_review_records (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    candidate_asset_id uuid not null references assets(id) on delete cascade,
    action text not null,
    match_fields text[] not null default '{}',
    note text,
    auto_merged boolean not null default false,
    created_by text,
    reviewed_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_duplicate_review_action_chk
        check (action in ('needs_merge_review', 'mark_duplicate', 'not_duplicate', 'dismiss')),
    constraint asset_duplicate_review_not_self_chk
        check (asset_id <> candidate_asset_id),
    constraint asset_duplicate_review_no_auto_merge_chk
        check (auto_merged = false),
    constraint asset_duplicate_review_match_fields_chk
        check (cardinality(match_fields) > 0),
    constraint asset_duplicate_review_note_len_chk
        check (note is null or length(trim(note)) <= 1000)
);

create index if not exists asset_duplicate_review_company_asset_idx
    on asset_duplicate_review_records(company_name, asset_id, reviewed_at desc);

create index if not exists asset_duplicate_review_company_candidate_idx
    on asset_duplicate_review_records(company_name, candidate_asset_id, reviewed_at desc);
