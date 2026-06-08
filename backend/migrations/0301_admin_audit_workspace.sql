-- Admin Audit production workspace
-- Routes: admin_audit_routes
-- GET /api/admin/audit
-- GET /api/admin/audit/:audit_id
-- POST /api/admin/audit/export
-- GET /api/admin/audit/subjects/:subject_type/:subject_id
-- Permissions: admin.audit.read, admin.audit.export, admin.audit.restricted
-- Mutating/export routes require x-sabertms-csrf and idempotency-key.
-- Stable errors: admin_audit_date_range_invalid, admin_audit_query_failed
-- Audit operation: admin_audit_exported

create table if not exists admin_audit_events (
    id uuid primary key,
    company_name text not null,
    source_audit_id uuid,
    actor_user_id uuid,
    actor_email text,
    route text not null,
    operation text not null,
    subject_type text,
    subject_id text,
    reason text,
    restricted boolean not null default false,
    redaction_state text not null default 'safe',
    occurred_at timestamptz not null default now(),
    correlation_id text,
    idempotency_key text,
    request_hash text,
    created_at timestamptz not null default now()
);

create index if not exists admin_audit_events_company_time_idx
    on admin_audit_events (company_name, occurred_at desc);

create index if not exists admin_audit_events_subject_idx
    on admin_audit_events (company_name, subject_type, subject_id, occurred_at desc);

create index if not exists admin_audit_events_route_operation_idx
    on admin_audit_events (company_name, route, operation, occurred_at desc);

-- admin_audit_events is a company-scoped projection over search_audit_log.
-- search_audit_log remains the immutable source of route-owned audit evidence.
