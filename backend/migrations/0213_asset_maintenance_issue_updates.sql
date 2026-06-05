-- Asset maintenance issue edit workflow backing PATCH /api/assets/:id/maintenance/:maintenance_id.

alter table asset_maintenance_issues
    add column if not exists notes text,
    add column if not exists closed_at timestamptz,
    add column if not exists updated_by text;

create index if not exists asset_maintenance_issues_company_closed_idx
    on asset_maintenance_issues (company_name, closed_at)
    where closed_at is not null;

create index if not exists asset_maintenance_issues_company_updated_idx
    on asset_maintenance_issues (company_name, updated_at desc);

create index if not exists asset_maintenance_issues_company_updated_by_idx
    on asset_maintenance_issues (company_name, updated_by)
    where updated_by is not null;
