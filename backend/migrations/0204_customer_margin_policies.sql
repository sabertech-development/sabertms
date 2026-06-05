create table if not exists customer_margin_policies (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    minimum_margin_pct numeric,
    approval_threshold_amount numeric,
    exception_approver text,
    effective_date date,
    expiration_date date,
    new_load_enforcement boolean not null default true,
    pricing_workflow_required boolean not null default true,
    pricing_review_queue text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_margin_policies_company_customer_unique unique (company_name, customer_id),
    constraint customer_margin_policies_margin_check check (
        minimum_margin_pct is null
        or (minimum_margin_pct >= 0 and minimum_margin_pct <= 100)
    ),
    constraint customer_margin_policies_threshold_check check (
        approval_threshold_amount is null or approval_threshold_amount >= 0
    ),
    constraint customer_margin_policies_date_range_check check (
        expiration_date is null
        or effective_date is null
        or expiration_date >= effective_date
    ),
    constraint customer_margin_policies_approver_check check (
        not pricing_workflow_required
        or nullif(exception_approver, '') is not null
    )
);

create index if not exists idx_customer_margin_policies_customer
    on customer_margin_policies (company_name, customer_id);

create index if not exists idx_customer_margin_policies_effective
    on customer_margin_policies (company_name, effective_date, expiration_date);

create index if not exists idx_customer_margin_policies_pricing_workflow
    on customer_margin_policies (company_name, pricing_workflow_required, pricing_review_queue)
    where pricing_workflow_required;

create index if not exists idx_customer_margin_policies_new_load
    on customer_margin_policies (company_name, new_load_enforcement)
    where new_load_enforcement;
