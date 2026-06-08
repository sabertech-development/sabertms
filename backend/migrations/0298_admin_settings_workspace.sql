-- Admin Settings production tenant configuration workspace.
--
-- Stores company-scoped supported settings sections and immutable redacted
-- audit evidence for changes. This migration adds no STLoads mutation, IBM
-- deployment resource, build step, commit, or push.

create table if not exists admin_tenant_settings (
    company_name text primary key,
    settings jsonb not null default '{}'::jsonb,
    version integer not null default 1,
    updated_by_user_id uuid,
    idempotency_key text,
    request_hash text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists admin_tenant_settings_updated_idx
    on admin_tenant_settings (company_name, updated_at desc);

create table if not exists admin_tenant_settings_audit (
    id uuid primary key,
    company_name text not null,
    section text not null,
    changed_fields text[] not null default '{}',
    before_values jsonb not null default '{}'::jsonb,
    after_values jsonb not null default '{}'::jsonb,
    changed_by_user_id uuid,
    change_reason text,
    correlation_id text,
    idempotency_key text,
    request_hash text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists admin_tenant_settings_audit_idempotency_uidx
    on admin_tenant_settings_audit (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists admin_tenant_settings_audit_company_created_idx
    on admin_tenant_settings_audit (company_name, created_at desc, id);

create index if not exists admin_tenant_settings_audit_section_idx
    on admin_tenant_settings_audit (company_name, section, created_at desc);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'admin.settings.read'),
        ('search_admin', 'admin.settings.write')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
