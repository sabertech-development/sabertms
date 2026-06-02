create table if not exists operations_supervisor_reviews (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    review_type text not null,
    source_module text not null,
    source_route text not null,
    related_record_type text not null,
    related_record_id text not null,
    severity text not null,
    status text not null default 'pending',
    owner text not null,
    reason text not null,
    requested_action text not null,
    risk_factors text[] not null default array[]::text[],
    decision text,
    decision_reason text,
    assigned_owner text,
    reviewer_id uuid,
    reviewer_email text,
    created_by uuid not null,
    created_by_email text not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    decided_at timestamptz,
    updated_at timestamptz not null default now(),
    constraint operations_supervisor_reviews_type_ck
        check (review_type in ('risky_override', 'stale_ownership', 'missed_sla', 'bulk_change', 'repeated_failure')),
    constraint operations_supervisor_reviews_severity_ck
        check (severity in ('normal', 'high', 'critical')),
    constraint operations_supervisor_reviews_status_ck
        check (status in ('pending', 'approved', 'rejected', 'info_requested', 'assigned')),
    constraint operations_supervisor_reviews_decision_ck
        check (decision is null or decision in ('approve', 'reject', 'request_info', 'assign')),
    constraint operations_supervisor_reviews_assignment_ck
        check (decision <> 'assign' or assigned_owner is not null)
);

create index if not exists operations_supervisor_reviews_company_status_idx
    on operations_supervisor_reviews (company_name, status, severity, created_at desc, id);

create index if not exists operations_supervisor_reviews_company_owner_idx
    on operations_supervisor_reviews (company_name, owner, status, created_at desc);

create index if not exists operations_supervisor_reviews_company_related_idx
    on operations_supervisor_reviews (company_name, related_record_type, related_record_id, created_at desc);

create index if not exists operations_supervisor_reviews_company_type_idx
    on operations_supervisor_reviews (company_name, review_type, status, created_at desc);
