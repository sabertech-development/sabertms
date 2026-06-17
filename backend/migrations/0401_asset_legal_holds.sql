-- Asset legal holds.
-- Preserves tenant-scoped legal hold state, release approval, destructive-action blockers, and purge blockers.

create table if not exists asset_legal_holds (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete restrict,
    hold_state text not null,
    hold_reason text not null,
    hold_owner text not null,
    effective_at timestamptz not null,
    release_approval text not null default 'not_requested',
    release_approved_by text,
    release_approved_at timestamptz,
    release_reason text,
    destructive_actions_blocked boolean not null default true,
    purge_blocked boolean not null default true,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_legal_holds_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_legal_holds_state_valid
        check (hold_state in ('active', 'released')),
    constraint asset_legal_holds_reason_not_blank
        check (length(trim(hold_reason)) > 0),
    constraint asset_legal_holds_owner_not_blank
        check (length(trim(hold_owner)) > 0),
    constraint asset_legal_holds_release_approval_valid
        check (release_approval in ('not_requested', 'pending', 'approved', 'rejected')),
    constraint asset_legal_holds_release_requires_approval
        check (
            hold_state <> 'released'
            or (
                release_approval = 'approved'
                and release_approved_by is not null
                and length(trim(release_approved_by)) > 0
                and release_approved_at is not null
                and release_reason is not null
                and length(trim(release_reason)) > 0
            )
        ),
    constraint asset_legal_holds_active_blocks_actions
        check (
            hold_state <> 'active'
            or (destructive_actions_blocked = true and purge_blocked = true)
        ),
    constraint asset_legal_holds_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_legal_holds_company_asset_idx
    on asset_legal_holds (company_name, asset_id);

create index if not exists asset_legal_holds_company_active_idx
    on asset_legal_holds (company_name, updated_at desc)
    where hold_state = 'active';
