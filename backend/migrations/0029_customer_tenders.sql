create table if not exists customer_tenders (
    id uuid primary key,
    company_name text not null,
    source text not null default 'manual',
    customer text not null,
    origin text not null,
    destination text not null,
    pickup_at timestamptz not null,
    delivery_at timestamptz not null,
    rate text,
    reference_numbers text[] not null default array[]::text[],
    notes text,
    state text not null default 'received',
    load_id uuid references loads(id) on delete set null,
    created_by uuid references users(id) on delete set null,
    updated_by uuid references users(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists customer_tenders_company_state_idx
    on customer_tenders (company_name, state, updated_at desc, id desc);

create index if not exists customer_tenders_company_lane_idx
    on customer_tenders (company_name, lower(customer), lower(origin), lower(destination), pickup_at);
