-- Admin Compliance production compliance workspace.
--
-- Stores company-scoped compliance policies, evidence, and active holds. This
-- migration adds no STLoads mutation, IBM deployment resource, build step,
-- commit, or push.

create table if not exists admin_compliance_policies (
    id uuid primary key,
    company_name text not null,
    policy_type text not null,
    name text not null,
    enabled boolean not null default true,
    retention_days integer,
    legal_hold_enabled boolean not null default false,
    values jsonb not null default '{}'::jsonb,
    version integer not null default 1,
    updated_by_user_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists admin_compliance_policies_company_id_uidx
    on admin_compliance_policies (company_name, id);

create index if not exists admin_compliance_policies_type_idx
    on admin_compliance_policies (company_name, policy_type, enabled);

create table if not exists admin_compliance_evidence (
    id uuid primary key,
    company_name text not null,
    evidence_type text not null,
    subject_type text not null,
    subject_id text,
    payload jsonb not null default '{}'::jsonb,
    restricted boolean not null default false,
    actor_user_id uuid,
    correlation_id text,
    idempotency_key text,
    request_hash text not null,
    created_at timestamptz not null default now()
);

create unique index if not exists admin_compliance_evidence_idempotency_uidx
    on admin_compliance_evidence (company_name, idempotency_key)
    where idempotency_key is not null;

create index if not exists admin_compliance_evidence_company_created_idx
    on admin_compliance_evidence (company_name, created_at desc, id);

create table if not exists admin_compliance_holds (
    id uuid primary key,
    company_name text not null,
    hold_type text not null,
    subject_type text not null,
    subject_id text,
    reason text not null,
    active boolean not null default true,
    created_by_user_id uuid,
    released_by_user_id uuid,
    released_at timestamptz,
    created_at timestamptz not null default now()
);

create index if not exists admin_compliance_holds_active_idx
    on admin_compliance_holds (company_name, active, created_at desc, id);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'admin.compliance.read'),
        ('search_admin', 'admin.compliance.write'),
        ('search_admin', 'admin.compliance.export'),
        ('search_admin', 'admin.compliance.restricted')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
