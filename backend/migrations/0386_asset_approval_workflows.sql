-- Asset approval workflows.
-- Preserves approval evidence for retire, restore, assignment override, compliance override, maintenance release, and dispatch hold override.

create table if not exists asset_approval_workflows (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    approval_action text not null,
    approval_status text not null,
    approver text,
    approval_timestamp timestamptz,
    reason text not null,
    rejection_note text,
    applies_to_route text not null,
    approved_effective boolean not null default false,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_approval_workflows_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_approval_workflows_action_valid
        check (approval_action in ('retire', 'restore', 'assignment_override', 'compliance_override', 'maintenance_release', 'dispatch_hold_override')),
    constraint asset_approval_workflows_status_valid
        check (approval_status in ('pending', 'approved', 'rejected', 'cancelled')),
    constraint asset_approval_workflows_reason_not_blank
        check (length(trim(reason)) > 0),
    constraint asset_approval_workflows_route_not_blank
        check (length(trim(applies_to_route)) > 0),
    constraint asset_approval_workflows_approved_actor_required
        check (approval_status <> 'approved' or (approver is not null and approval_timestamp is not null and approved_effective)),
    constraint asset_approval_workflows_rejection_note_required
        check (approval_status <> 'rejected' or rejection_note is not null),
    constraint asset_approval_workflows_company_asset_action_unique
        unique (company_name, asset_id, approval_action)
);

create index if not exists asset_approval_workflows_company_asset_idx
    on asset_approval_workflows (company_name, asset_id, updated_at desc);

create index if not exists asset_approval_workflows_company_action_effective_idx
    on asset_approval_workflows (company_name, asset_id, approval_action, approved_effective);
