-- Asset stale data review cycle.
-- Preserves reviewed section evidence, stale data flags, owner task routing, completion state, next review dates, and audit-ready outcome metadata.

create table if not exists asset_stale_data_reviews (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    reviewed_sections text[] not null default array[]::text[],
    stale_sections text[] not null default array[]::text[],
    policy_days integer not null,
    last_reviewed_at timestamptz,
    review_completed_at timestamptz,
    next_review_due_at timestamptz not null,
    review_status text not null,
    owner text not null,
    owner_task_route text not null,
    review_outcome text,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_stale_data_reviews_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_stale_data_reviews_sections_reviewed_valid
        check (reviewed_sections <@ array['profile', 'ownership', 'compliance', 'maintenance_schedule', 'telematics_profile', 'terminal']::text[]),
    constraint asset_stale_data_reviews_sections_stale_valid
        check (stale_sections <@ array['profile', 'ownership', 'compliance', 'maintenance_schedule', 'telematics_profile', 'terminal']::text[]),
    constraint asset_stale_data_reviews_policy_positive
        check (policy_days between 1 and 3660),
    constraint asset_stale_data_reviews_status_valid
        check (review_status in ('current', 'due', 'overdue', 'completed')),
    constraint asset_stale_data_reviews_completed_outcome
        check (review_status <> 'completed' or review_outcome is not null),
    constraint asset_stale_data_reviews_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_stale_data_reviews_owner_task_route_not_blank
        check (length(trim(owner_task_route)) > 0),
    constraint asset_stale_data_reviews_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_stale_data_reviews_company_asset_idx
    on asset_stale_data_reviews (company_name, asset_id);

create index if not exists asset_stale_data_reviews_company_due_idx
    on asset_stale_data_reviews (company_name, review_status, next_review_due_at);

create index if not exists asset_stale_data_reviews_company_owner_idx
    on asset_stale_data_reviews (company_name, owner, next_review_due_at);
