create table if not exists customer_bulk_action_runs (
    id uuid primary key,
    company_name text not null,
    action_type text not null,
    status text not null default 'preview',
    preview_token text not null,
    requested_customer_ids uuid[] not null default '{}',
    affected_customer_ids uuid[] not null default '{}',
    skipped_customer_ids uuid[] not null default '{}',
    requested_count integer not null default 0,
    affected_count integer not null default 0,
    skipped_count integer not null default 0,
    requested_by text,
    action_payload jsonb not null default '{}'::jsonb,
    conflict_summary text[] not null default '{}',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_bulk_action_runs_action_check check (
        action_type in (
            'owner_assignment',
            'status_update',
            'archive',
            'export',
            'service_rule_update',
            'document_requirement_update'
        )
    ),
    constraint customer_bulk_action_runs_status_check check (
        status in ('preview', 'executed', 'blocked')
    ),
    constraint customer_bulk_action_runs_counts_check check (
        requested_count >= 0 and affected_count >= 0 and skipped_count >= 0
    ),
    constraint customer_bulk_action_runs_preview_token_present check (
        length(trim(preview_token)) > 0
    )
);

create unique index if not exists customer_bulk_action_runs_company_preview_token_idx
    on customer_bulk_action_runs (company_name, preview_token);

create index if not exists customer_bulk_action_runs_company_created_idx
    on customer_bulk_action_runs (company_name, created_at desc);
