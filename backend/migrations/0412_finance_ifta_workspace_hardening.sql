-- Finance IFTA workspace hardening added after the original 0295 migration.
--
-- Keep 0295 immutable for environments where it has already been applied;
-- this migration carries the additive date-window, idempotency, and role
-- permission changes forward without changing the applied 0295 checksum.

create index if not exists finance_ifta_periods_date_window_idx
    on finance_ifta_periods (company_name, date_start, date_end)
    where date_start is not null and date_end is not null;

create table if not exists finance_ifta_idempotency (
    id uuid primary key,
    company_name text not null,
    route text not null,
    idempotency_key text not null,
    request_hash text not null,
    response_status integer,
    response_body jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create unique index if not exists finance_ifta_idempotency_route_key_uidx
    on finance_ifta_idempotency (company_name, route, idempotency_key);

create index if not exists finance_ifta_idempotency_created_idx
    on finance_ifta_idempotency (company_name, route, created_at desc);

insert into role_permissions (role_id, permission)
select roles.id, permissions.permission
from roles
join (
    values
        ('search_admin', 'finance.ifta.support'),
        ('ifta_operator', 'finance.ifta.read'),
        ('ifta_finance_manager', 'finance.ifta.read'),
        ('ifta_finance_manager', 'finance.ifta.write'),
        ('ifta_finance_manager', 'finance.ifta.recalculate'),
        ('ifta_finance_manager', 'finance.ifta.close'),
        ('ifta_finance_manager', 'finance.ifta.export'),
        ('ifta_compliance_reviewer', 'finance.ifta.read'),
        ('ifta_compliance_reviewer', 'finance.ifta.close'),
        ('ifta_restricted_user', 'finance.ifta.read'),
        ('ifta_restricted_user', 'finance.ifta.restricted'),
        ('ifta_support_admin', 'finance.ifta.read'),
        ('ifta_support_admin', 'finance.ifta.support'),
        ('ifta_read_only_auditor', 'finance.ifta.read')
) as permissions(role_name, permission) on permissions.role_name = roles.name
on conflict (role_id, permission) do nothing;
