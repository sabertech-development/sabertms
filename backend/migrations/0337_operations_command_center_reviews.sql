create table if not exists operations_command_center_reviews (
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    review_state text not null,
    reviewed_by text not null,
    reviewed_by_id uuid not null,
    reason text not null,
    source_hash text not null,
    correlation_id text,
    reviewed_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (company_name, item_id)
);

create index if not exists operations_command_center_reviews_company_module_idx
    on operations_command_center_reviews (company_name, module, reviewed_at desc);

create index if not exists operations_command_center_reviews_company_record_idx
    on operations_command_center_reviews (company_name, record_id);

create index if not exists operations_command_center_reviews_company_source_hash_idx
    on operations_command_center_reviews (company_name, source_hash);
