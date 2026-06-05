create table if not exists customer_segments (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    segment_type text not null,
    segment_label text not null,
    custom_segment_name text,
    service_rule_ids uuid[] not null default '{}',
    automation_rule_ids uuid[] not null default '{}',
    saved_view_key text,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_segments_type_check check (
        segment_type in (
            'strategic',
            'transactional',
            'high_touch',
            'enterprise',
            'inactive',
            'at_risk',
            'custom'
        )
    ),
    constraint customer_segments_custom_name_check check (
        segment_type <> 'custom' or nullif(custom_segment_name, '') is not null
    ),
    constraint customer_segments_saved_view_key_check check (
        saved_view_key is null or saved_view_key ~ '^[a-z0-9_]{1,80}$'
    ),
    constraint customer_segments_company_customer_segment_unique unique (
        company_name,
        customer_id,
        segment_type,
        custom_segment_name
    )
);

create index if not exists idx_customer_segments_customer
    on customer_segments (company_name, customer_id);

create index if not exists idx_customer_segments_filter
    on customer_segments (company_name, segment_type, customer_id);

create index if not exists idx_customer_segments_saved_view
    on customer_segments (company_name, saved_view_key)
    where saved_view_key is not null;

create index if not exists idx_customer_segments_service_rules
    on customer_segments using gin (service_rule_ids);

create index if not exists idx_customer_segments_automation_rules
    on customer_segments using gin (automation_rule_ids);
