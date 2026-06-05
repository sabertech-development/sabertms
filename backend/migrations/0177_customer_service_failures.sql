-- Customer service failure workflow.
--
-- Stores tenant-scoped service failures linked to customers, optional loads,
-- tasks, and scorecard snapshots. Notes are split into customer-facing and
-- internal fields so API responses can preserve the intended audience.

create table if not exists customer_service_failures (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    load_id uuid references loads(id) on delete set null,
    task_id uuid references tasks(id) on delete set null,
    scorecard_id uuid references customer_scorecards(id) on delete set null,
    failure_number text not null,
    failure_type text not null,
    status text not null,
    root_cause text,
    owner text,
    resolution text,
    occurred_at timestamptz,
    resolved_at timestamptz,
    customer_facing_note text,
    internal_note text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_service_failures_status_check check (
        status in (
            'open',
            'investigating',
            'customer_review',
            'corrective_action',
            'resolved',
            'closed'
        )
    ),
    constraint customer_service_failures_type_not_blank check (btrim(failure_type) <> ''),
    constraint customer_service_failures_number_not_blank check (btrim(failure_number) <> ''),
    constraint customer_service_failures_resolved_check check (resolved_at is null or occurred_at is null or resolved_at >= occurred_at)
);

create unique index if not exists customer_service_failures_company_customer_number_idx
    on customer_service_failures(company_name, customer_id, lower(failure_number));

create index if not exists customer_service_failures_company_customer_status_idx
    on customer_service_failures(company_name, customer_id, status, occurred_at desc nulls last);

create index if not exists customer_service_failures_load_idx
    on customer_service_failures(load_id) where load_id is not null;

create index if not exists customer_service_failures_task_idx
    on customer_service_failures(task_id) where task_id is not null;

create index if not exists customer_service_failures_scorecard_idx
    on customer_service_failures(scorecard_id) where scorecard_id is not null;
