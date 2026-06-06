-- Asset database table foundation for import batches and asset-owned audit events.
-- Rollback: export asset_import_batches and asset_audit_events with matching search_audit_log evidence before dropping these tables.

create table if not exists asset_import_batches (
    id uuid primary key,
    company_name text not null,
    validation_token text not null,
    idempotency_key text not null,
    request_hash text not null,
    status text not null default 'completed',
    accepted_count integer not null default 0,
    rejected_count integer not null default 0,
    created_count integer not null default 0,
    created_asset_ids uuid[] not null default '{}',
    error_summary jsonb not null default '[]'::jsonb,
    source_file_name text,
    created_by_user_id uuid,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_import_batches_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_import_batches_validation_token_check check (length(trim(validation_token)) between 16 and 128),
    constraint asset_import_batches_idempotency_key_check check (length(trim(idempotency_key)) between 8 and 128),
    constraint asset_import_batches_request_hash_check check (length(trim(request_hash)) between 32 and 128),
    constraint asset_import_batches_status_check check (
        status in ('validated', 'completed', 'failed', 'replayed', 'cancelled')
    ),
    constraint asset_import_batches_counts_check check (
        accepted_count >= 0
        and rejected_count >= 0
        and created_count >= 0
        and created_count <= accepted_count
    ),
    constraint asset_import_batches_source_file_name_check check (
        source_file_name is null or length(source_file_name) <= 255
    )
);

create unique index if not exists asset_import_batches_company_idempotency_uidx
    on asset_import_batches(company_name, idempotency_key);

create index if not exists asset_import_batches_company_token_idx
    on asset_import_batches(company_name, validation_token, created_at desc);

create index if not exists asset_import_batches_company_created_idx
    on asset_import_batches(company_name, created_at desc);

create table if not exists asset_audit_events (
    id uuid primary key,
    company_name text not null,
    asset_id uuid references assets(id) on delete set null,
    route text not null,
    operation text not null,
    event_type text not null,
    actor_user_id uuid,
    actor_email text,
    correlation_id text,
    search_audit_log_id uuid,
    before_snapshot jsonb,
    after_snapshot jsonb,
    changed_fields jsonb not null default '[]'::jsonb,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint asset_audit_events_company_not_blank check (length(trim(company_name)) > 0),
    constraint asset_audit_events_route_not_blank check (length(trim(route)) > 0 and length(route) <= 200),
    constraint asset_audit_events_operation_not_blank check (length(trim(operation)) > 0 and length(operation) <= 120),
    constraint asset_audit_events_type_check check (
        event_type in (
            'profile',
            'assignment',
            'maintenance',
            'compliance',
            'document',
            'telematics',
            'location',
            'cost',
            'export',
            'import',
            'hold',
            'inspection',
            'retirement',
            'duplicate_review',
            'system'
        )
    )
);

create index if not exists asset_audit_events_company_asset_idx
    on asset_audit_events(company_name, asset_id, created_at desc)
    where asset_id is not null;

create index if not exists asset_audit_events_company_operation_idx
    on asset_audit_events(company_name, operation, created_at desc);

create index if not exists asset_audit_events_company_correlation_idx
    on asset_audit_events(company_name, correlation_id, created_at desc)
    where correlation_id is not null;

create index if not exists asset_audit_events_company_route_idx
    on asset_audit_events(company_name, route, created_at desc);
