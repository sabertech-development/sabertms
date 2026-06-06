-- Durable Location needs-review workflow state.
--
-- Rollback: export active location review evidence and search_audit_log rows for
-- route POST /api/locations/:id/needs-review and
-- POST /api/locations/:id/needs-review/complete, restore affected
-- locations.status/status_reason/owner from the exported evidence, then drop
-- location_review_records.

create table if not exists location_review_records (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    location_id uuid not null references locations(id) on delete cascade,
    review_state text not null,
    source text not null,
    reason text not null,
    owner text not null,
    due_date date,
    next_review_date date,
    completed_at timestamptz,
    completion_reason text,
    task_id uuid,
    notes text,
    active boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint location_review_records_state_check
        check (review_state in ('needs_review', 'completed', 'superseded')),
    constraint location_review_records_source_check
        check (source in ('data_quality', 'operator', 'stale_review', 'geocode_review')),
    constraint location_review_records_reason_check
        check (length(btrim(reason)) > 0),
    constraint location_review_records_owner_check
        check (length(btrim(owner)) > 0),
    constraint location_review_records_completion_reason_check
        check (review_state <> 'completed' or length(btrim(coalesce(completion_reason, ''))) > 0),
    constraint location_review_records_completed_at_check
        check (review_state <> 'completed' or completed_at is not null)
);

create unique index if not exists location_review_records_active_uidx
    on location_review_records (company_name, location_id)
    where active and review_state = 'needs_review';

create index if not exists location_review_records_company_location_idx
    on location_review_records (company_name, location_id, review_state, created_at desc);

create index if not exists location_review_records_owner_idx
    on location_review_records (company_name, owner, review_state, due_date, created_at desc)
    where active;

create index if not exists location_review_records_next_review_idx
    on location_review_records (company_name, next_review_date, owner)
    where next_review_date is not null;
