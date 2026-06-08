-- Admin Search Quality production workspace
-- Routes: admin_search_quality_routes
-- GET /api/admin/search-quality
-- GET /api/admin/search-quality/issues
-- PATCH /api/admin/search-quality/issues/:issue_id
-- POST /api/admin/search-quality/reindex-runs
-- GET /api/admin/search-quality/reindex-runs/:run_id
-- GET /api/admin/search-quality/export
-- Permissions: admin.search_quality.read, admin.search_quality.write,
-- admin.search_quality.reindex, admin.search_quality.export,
-- admin.search_quality.restricted
-- Mutating routes require x-sabertms-csrf and idempotency-key.
-- Stable errors: admin_search_quality_reindex_reason_required,
-- admin_search_quality_issue_query_failed, admin_search_quality_exported

create table if not exists admin_search_quality_issues (
    id uuid primary key,
    company_name text not null,
    issue_type text not null,
    severity text not null,
    status text not null default 'open',
    scope text not null,
    record_type text,
    record_id text,
    evidence jsonb not null default '{}'::jsonb,
    owner text,
    resolution_note text,
    reason text,
    correlation_id text,
    idempotency_key text,
    created_by_user_id uuid,
    updated_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists admin_search_quality_issues_company_status_idx
    on admin_search_quality_issues (company_name, status, severity, updated_at desc);

create index if not exists admin_search_quality_issues_scope_idx
    on admin_search_quality_issues (company_name, scope, issue_type, updated_at desc);

create index if not exists admin_search_quality_issues_record_idx
    on admin_search_quality_issues (company_name, record_type, record_id);

create table if not exists admin_search_quality_reindex_runs (
    id uuid primary key,
    company_name text not null,
    scope text not null,
    status text not null default 'queued',
    reason text not null,
    broad_run boolean not null default false,
    dry_run boolean not null default true,
    requested_by_user_id uuid,
    evidence jsonb not null default '{}'::jsonb,
    correlation_id text,
    idempotency_key text,
    created_at timestamptz not null default now(),
    completed_at timestamptz
);

create index if not exists admin_search_quality_reindex_runs_company_idx
    on admin_search_quality_reindex_runs (company_name, created_at desc);

create index if not exists admin_search_quality_reindex_runs_status_idx
    on admin_search_quality_reindex_runs (company_name, status, created_at desc);

-- search_quality_events is the route-owned telemetry source summarized by the
-- admin search-quality workspace. It remains company-scoped and redacted before
-- browser exposure.
