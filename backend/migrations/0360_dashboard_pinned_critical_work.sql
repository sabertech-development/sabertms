create table if not exists dashboard_pinned_critical_work (
    id uuid primary key,
    company_name text not null,
    source_record_kind text not null,
    source_record_id uuid not null,
    reason text not null,
    owner_user_id uuid not null,
    owner_email text not null,
    expires_at timestamptz,
    audit_reference text not null,
    created_by_user_id uuid not null,
    created_at timestamptz not null default now(),
    removed_at timestamptz,
    removed_by_user_id uuid,
    remove_reason text
);

create unique index if not exists dashboard_pinned_critical_work_active_unique
    on dashboard_pinned_critical_work(company_name, source_record_kind, source_record_id)
    where removed_at is null;

create index if not exists dashboard_pinned_critical_work_visible_idx
    on dashboard_pinned_critical_work(company_name, source_record_kind, source_record_id, created_at desc)
    where removed_at is null;

create index if not exists dashboard_pinned_critical_work_expiry_idx
    on dashboard_pinned_critical_work(company_name, expires_at)
    where removed_at is null and expires_at is not null;

