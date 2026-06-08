-- Admin Integrations production integration control center.
--
-- Stores company-scoped configured integrations and immutable redacted event
-- history. This migration adds no STLoads mutation, IBM deployment resource,
-- build step, commit, or push.

create table if not exists admin_integrations (
    id uuid primary key,
    company_name text not null,
    provider text not null,
    display_name text not null,
    enabled boolean not null default false,
    health_status text not null default 'disabled',
    config jsonb not null default '{}'::jsonb,
    credential_ref text,
    version integer not null default 1,
    updated_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists admin_integrations_company_provider_uidx
    on admin_integrations (company_name, provider);

create unique index if not exists admin_integrations_company_id_uidx
    on admin_integrations (company_name, id);

create index if not exists admin_integrations_health_idx
    on admin_integrations (company_name, health_status, provider);

create table if not exists admin_integration_events (
    id uuid primary key,
    company_name text not null,
    integration_id uuid not null,
    provider text not null,
    operation text not null,
    payload jsonb not null default '{}'::jsonb,
    actor_user_id uuid,
    reason text,
    correlation_id text,
    idempotency_key text,
    request_hash text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists admin_integration_events_idempotency_uidx
    on admin_integration_events (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists admin_integration_events_integration_idx
    on admin_integration_events (company_name, integration_id, created_at desc, id);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'admin.integrations.read'),
        ('search_admin', 'admin.integrations.write'),
        ('search_admin', 'admin.integrations.test'),
        ('search_admin', 'admin.integrations.rotate_secret'),
        ('search_admin', 'admin.integrations.events')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
