-- Asset regulatory jurisdiction rules.
-- Preserves tenant-scoped jurisdiction requirements and assignment blocker state.

create table if not exists asset_regulatory_jurisdiction_rules (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    asset_type text not null,
    operating_region text not null,
    permit_type text not null,
    inspection_rule text not null,
    compliance_document_id text,
    requirement_status text not null default 'missing_permit',
    missing_permit_blocker boolean not null default true,
    expired_requirement_blocker boolean not null default false,
    assignment_blocked boolean not null default true,
    owner text not null,
    resolution text,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_regulatory_jurisdiction_rules_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_regulatory_jurisdiction_rules_asset_type_not_blank
        check (length(trim(asset_type)) > 0),
    constraint asset_regulatory_jurisdiction_rules_region_not_blank
        check (length(trim(operating_region)) > 0),
    constraint asset_regulatory_jurisdiction_rules_permit_type_not_blank
        check (length(trim(permit_type)) > 0),
    constraint asset_regulatory_jurisdiction_rules_inspection_not_blank
        check (length(trim(inspection_rule)) > 0),
    constraint asset_regulatory_jurisdiction_rules_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_regulatory_jurisdiction_rules_status_check
        check (requirement_status in ('missing_permit', 'expired', 'pending_review', 'compliant', 'waived')),
    constraint asset_regulatory_jurisdiction_rules_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_regulatory_jurisdiction_rules_company_asset_idx
    on asset_regulatory_jurisdiction_rules (company_name, asset_id);

create index if not exists asset_regulatory_jurisdiction_rules_company_region_idx
    on asset_regulatory_jurisdiction_rules (company_name, operating_region, permit_type, assignment_blocked);
