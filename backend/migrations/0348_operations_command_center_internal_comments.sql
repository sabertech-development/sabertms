create table if not exists operations_command_center_internal_comments (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    item_id text not null,
    module text not null,
    record_id text not null,
    source_route text not null,
    body text not null,
    comment_state text not null default 'visible',
    created_by text not null,
    created_by_id uuid not null,
    correlation_id text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists operations_command_center_internal_comments_company_item_idx
    on operations_command_center_internal_comments (company_name, item_id, created_at desc, id);

create index if not exists operations_command_center_internal_comments_company_source_idx
    on operations_command_center_internal_comments (company_name, module, record_id, created_at desc);

create index if not exists operations_command_center_internal_comments_company_actor_idx
    on operations_command_center_internal_comments (company_name, created_by_id, created_at desc);
