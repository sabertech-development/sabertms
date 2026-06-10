create table if not exists asset_lease_buyout_return_workflows (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    workflow_state text not null default 'draft',
    buyout_review boolean not null default false,
    return_inspection_completed boolean not null default false,
    return_document_id uuid not null,
    decision_document_id uuid not null,
    final_mileage integer not null,
    damage_review text not null default 'none',
    approval_state text not null default 'pending',
    approved_by text,
    approved_at timestamptz,
    dispatch_blocked boolean not null default false,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_lease_buyout_return_workflows_company_asset_uidx unique (company_name, asset_id),
    constraint asset_lease_buyout_return_workflows_state_chk check (
        workflow_state in (
            'draft',
            'buyout_review',
            'return_inspection',
            'pending_approval',
            'buyout_completed',
            'return_completed',
            'cancelled'
        )
    ),
    constraint asset_lease_buyout_return_workflows_damage_chk check (
        damage_review in ('none', 'minor', 'major', 'unresolved')
    ),
    constraint asset_lease_buyout_return_workflows_approval_chk check (
        approval_state in ('pending', 'approved', 'rejected')
    ),
    constraint asset_lease_buyout_return_workflows_final_mileage_chk check (final_mileage >= 0),
    constraint asset_lease_buyout_return_workflows_completion_approval_chk check (
        workflow_state not in ('buyout_completed', 'return_completed')
        or (
            approval_state = 'approved'
            and nullif(trim(approved_by), '') is not null
            and approved_at is not null
        )
    ),
    constraint asset_lease_buyout_return_workflows_buyout_review_chk check (
        workflow_state <> 'buyout_completed'
        or buyout_review
    ),
    constraint asset_lease_buyout_return_workflows_return_complete_chk check (
        workflow_state <> 'return_completed'
        or (
            return_inspection_completed
            and dispatch_blocked
            and damage_review <> 'unresolved'
        )
    )
);

create index if not exists asset_lease_buyout_return_workflows_company_state_idx
    on asset_lease_buyout_return_workflows (company_name, workflow_state);

create index if not exists asset_lease_buyout_return_workflows_company_approval_idx
    on asset_lease_buyout_return_workflows (company_name, approval_state);

create index if not exists asset_lease_buyout_return_workflows_dispatch_blocked_idx
    on asset_lease_buyout_return_workflows (company_name, asset_id)
    where dispatch_blocked;
