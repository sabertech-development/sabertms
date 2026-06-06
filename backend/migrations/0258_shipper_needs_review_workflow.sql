-- Durable shipper needs-review workflow state.
-- Rollback: drop shipper_review_records after exporting active review, completion, owner, and next-review audit evidence.

create table if not exists shipper_review_records (
    id uuid primary key,
    company_name text not null,
    shipper_id uuid not null,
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
    constraint shipper_review_records_state_chk
        check (review_state in ('needs_review', 'completed', 'superseded')),
    constraint shipper_review_records_source_chk
        check (source in ('data_quality', 'operator', 'stale_review', 'performance_risk')),
    constraint shipper_review_records_reason_chk
        check (nullif(trim(reason), '') is not null),
    constraint shipper_review_records_owner_chk
        check (nullif(trim(owner), '') is not null),
    constraint shipper_review_records_completion_reason_chk
        check (review_state <> 'completed' or nullif(trim(coalesce(completion_reason, '')), '') is not null),
    constraint shipper_review_records_completed_at_chk
        check (review_state <> 'completed' or completed_at is not null)
);

create unique index if not exists shipper_review_records_active_uidx
    on shipper_review_records(company_name, shipper_id)
    where active and review_state = 'needs_review';

create index if not exists shipper_review_records_company_shipper_idx
    on shipper_review_records(company_name, shipper_id, review_state, created_at desc);

create index if not exists shipper_review_records_owner_idx
    on shipper_review_records(company_name, owner, review_state, due_date, created_at desc)
    where active;

create index if not exists shipper_review_records_next_review_idx
    on shipper_review_records(company_name, next_review_date, owner)
    where next_review_date is not null;
