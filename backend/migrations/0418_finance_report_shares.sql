create table if not exists finance_report_shares (
    id uuid primary key,
    company_name text not null,
    owner_user_id uuid not null,
    resource_kind text not null,
    resource_id uuid not null,
    target_scope text not null,
    target_ref text not null,
    permission_level text not null default 'view',
    expires_at timestamptz,
    access_review_state text not null default 'pending',
    revoked_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

alter table finance_report_shares
    add column if not exists company_name text not null default '',
    add column if not exists owner_user_id uuid,
    add column if not exists resource_kind text not null default 'run',
    add column if not exists resource_id uuid,
    add column if not exists target_scope text not null default 'user',
    add column if not exists target_ref text not null default '',
    add column if not exists permission_level text not null default 'view',
    add column if not exists expires_at timestamptz,
    add column if not exists access_review_state text not null default 'pending',
    add column if not exists revoked_at timestamptz,
    add column if not exists created_at timestamptz not null default now(),
    add column if not exists updated_at timestamptz not null default now();

alter table finance_report_shares
    add constraint finance_report_shares_resource_kind_chk
        check (resource_kind in ('preset', 'run', 'export')) not valid,
    add constraint finance_report_shares_target_scope_chk
        check (target_scope in ('user', 'team', 'role')) not valid,
    add constraint finance_report_shares_permission_level_chk
        check (permission_level in ('view', 'export')) not valid,
    add constraint finance_report_shares_access_review_state_chk
        check (access_review_state in ('pending', 'approved', 'rejected', 'expired', 'revoked')) not valid;

create index if not exists finance_report_shares_company_owner_idx
    on finance_report_shares (company_name, owner_user_id, updated_at desc);

create index if not exists finance_report_shares_company_resource_idx
    on finance_report_shares (company_name, resource_kind, resource_id)
    where revoked_at is null;
