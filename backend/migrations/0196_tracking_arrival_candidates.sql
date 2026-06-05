-- Durable auto-arrival/departure candidate review state.
-- Rollback: drop tracking_arrival_candidates after confirming no pending candidate review data is needed.

create table if not exists tracking_arrival_candidates (
    candidate_id uuid primary key,
    company_name text not null,
    load_id uuid not null references loads(id) on delete cascade,
    tracking_event_id uuid not null references load_events(id) on delete cascade,
    geofence_id uuid,
    candidate_type text not null,
    candidate_state text not null default 'pending',
    source text not null,
    confidence double precision,
    occurred_at timestamptz not null,
    location_id uuid,
    facility_name text,
    reason text,
    decision_reason text,
    decided_by uuid,
    decided_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint tracking_arrival_candidates_type_check
        check (candidate_type in ('arrival', 'departure')),
    constraint tracking_arrival_candidates_state_check
        check (candidate_state in ('pending', 'confirmed', 'rejected')),
    constraint tracking_arrival_candidates_confidence_check
        check (confidence is null or (confidence >= 0 and confidence <= 1)),
    constraint tracking_arrival_candidates_decision_check
        check (
            (candidate_state = 'pending' and decided_by is null and decided_at is null)
            or (candidate_state in ('confirmed', 'rejected') and decided_by is not null and decided_at is not null)
        )
);

create unique index if not exists tracking_arrival_candidates_event_idx
    on tracking_arrival_candidates(company_name, load_id, tracking_event_id);

create index if not exists tracking_arrival_candidates_review_idx
    on tracking_arrival_candidates(company_name, load_id, candidate_state, occurred_at desc, created_at desc);

create index if not exists tracking_arrival_candidates_geofence_idx
    on tracking_arrival_candidates(company_name, geofence_id, candidate_state, occurred_at desc)
    where geofence_id is not null;
