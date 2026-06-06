create table if not exists customer_stale_data_reviews (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    customer_section text not null,
    owner_user_id uuid references users(id) on delete set null,
    owner_group text,
    review_status text not null default 'pending',
    last_reviewed_at timestamptz,
    next_review_at timestamptz not null,
    completed_at timestamptz,
    completion_notes text,
    source_updated_at timestamptz,
    stale boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_stale_data_reviews_section_check check (
        customer_section in ('profile', 'contacts', 'billing_rules', 'service_rules', 'locations', 'contracts')
    ),
    constraint customer_stale_data_reviews_status_check check (
        review_status in ('pending', 'in_progress', 'completed', 'waived')
    ),
    constraint customer_stale_data_reviews_owner_check check (
        owner_user_id is not null or nullif(trim(owner_group), '') is not null
    ),
    constraint customer_stale_data_reviews_schedule_check check (
        last_reviewed_at is null or next_review_at >= last_reviewed_at
    )
);

create unique index if not exists customer_stale_data_reviews_unique
    on customer_stale_data_reviews (company_name, customer_id, customer_section);

create index if not exists customer_stale_data_reviews_due_idx
    on customer_stale_data_reviews (company_name, next_review_at, review_status, customer_section);

create index if not exists customer_stale_data_reviews_customer_idx
    on customer_stale_data_reviews (company_name, customer_id, customer_section);
