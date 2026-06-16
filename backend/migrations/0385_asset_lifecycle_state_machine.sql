-- Asset lifecycle state machine.
-- Preserves allowed transitions, side effects, assignment state, hold side effects, and approval requirements.

create table if not exists asset_lifecycle_states (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    lifecycle_state text not null,
    previous_state text,
    transition_reason text not null,
    side_effects text[] not null default array[]::text[],
    assignment_allowed boolean not null default false,
    dispatch_hold_applied boolean not null default false,
    maintenance_release_required boolean not null default false,
    approval_required boolean not null default false,
    owner text not null,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_lifecycle_states_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_lifecycle_states_state_valid
        check (lifecycle_state in ('available', 'assigned', 'in_service', 'out_of_service', 'maintenance', 'compliance_hold', 'dispatch_hold', 'retired', 'restored')),
    constraint asset_lifecycle_states_previous_valid
        check (previous_state is null or previous_state in ('available', 'assigned', 'in_service', 'out_of_service', 'maintenance', 'compliance_hold', 'dispatch_hold', 'retired', 'restored')),
    constraint asset_lifecycle_states_reason_not_blank
        check (length(trim(transition_reason)) > 0),
    constraint asset_lifecycle_states_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_lifecycle_states_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_lifecycle_states_company_asset_idx
    on asset_lifecycle_states (company_name, asset_id);

create index if not exists asset_lifecycle_states_company_state_idx
    on asset_lifecycle_states (company_name, lifecycle_state, approval_required);
