create table if not exists asset_warranty_links (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    maintenance_issue_id uuid references asset_maintenance_issues(id) on delete set null,
    warranty_provider text not null,
    coverage_type text not null,
    start_date date not null,
    expiration_date date not null,
    mileage_limit integer,
    hour_limit integer,
    claim_number text,
    claim_status text not null default 'not_filed',
    warranty_document_id uuid not null,
    eligibility_status text not null default 'unknown',
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_warranty_provider_not_blank check (length(trim(warranty_provider)) > 0),
    constraint asset_warranty_coverage_type_not_blank check (length(trim(coverage_type)) > 0),
    constraint asset_warranty_expiration_after_start check (expiration_date >= start_date),
    constraint asset_warranty_mileage_limit_non_negative check (mileage_limit is null or mileage_limit >= 0),
    constraint asset_warranty_hour_limit_non_negative check (hour_limit is null or hour_limit >= 0),
    constraint asset_warranty_claim_status_check check (claim_status in ('not_filed', 'draft', 'submitted', 'approved', 'denied', 'paid', 'closed')),
    constraint asset_warranty_eligibility_status_check check (eligibility_status in ('eligible', 'review_required', 'expired', 'limit_exceeded', 'not_covered', 'unknown')),
    constraint asset_warranty_eligible_issue_check check (eligibility_status <> 'eligible' or maintenance_issue_id is not null)
);

create unique index if not exists asset_warranty_company_asset_coverage_doc_idx
    on asset_warranty_links (company_name, asset_id, lower(warranty_provider), lower(coverage_type), warranty_document_id);

create index if not exists asset_warranty_company_asset_expiration_idx
    on asset_warranty_links (company_name, asset_id, expiration_date);

create index if not exists asset_warranty_company_eligibility_idx
    on asset_warranty_links (company_name, eligibility_status);

create index if not exists asset_warranty_company_claim_idx
    on asset_warranty_links (company_name, claim_status, claim_number);
