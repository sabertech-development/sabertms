-- Customer scorecards.
--
-- Stores tenant-scoped customer scorecard snapshots calculated from operational
-- counts. Margin values are financial and must be permission-gated by the API.

create table if not exists customer_scorecards (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    period_start date,
    period_end date,
    on_time_pickup_pct numeric,
    on_time_delivery_pct numeric,
    tender_acceptance_pct numeric,
    claim_rate_pct numeric,
    billing_dispute_rate_pct numeric,
    margin_pct numeric,
    shipment_volume bigint not null default 0,
    service_sla_pct numeric,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_scorecards_period_check check (period_start is null or period_end is null or period_start <= period_end)
);

create index if not exists customer_scorecards_company_customer_idx
    on customer_scorecards(company_name, customer_id, updated_at desc);
