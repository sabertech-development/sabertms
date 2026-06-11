-- Asset insurance claims.
-- Preserves tenant-scoped claim linkage, financial redaction evidence, and resolution state.

create table if not exists asset_insurance_claims (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    accident_reference text,
    damage_report_id text,
    maintenance_issue_id text,
    document_ids text[] not null default '{}',
    accounting_reference text,
    claim_number text not null,
    carrier text not null,
    claim_amount numeric(12, 2),
    currency text not null default 'USD',
    claim_status text not null default 'open',
    owner text not null,
    resolution text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_insurance_claims_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_insurance_claims_claim_number_not_blank
        check (length(trim(claim_number)) > 0),
    constraint asset_insurance_claims_carrier_not_blank
        check (length(trim(carrier)) > 0),
    constraint asset_insurance_claims_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_insurance_claims_amount_non_negative
        check (claim_amount is null or claim_amount >= 0),
    constraint asset_insurance_claims_status_check
        check (claim_status in ('open', 'submitted', 'under_review', 'approved', 'denied', 'paid', 'closed')),
    constraint asset_insurance_claims_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_insurance_claims_company_asset_idx
    on asset_insurance_claims (company_name, asset_id);

create index if not exists asset_insurance_claims_company_status_idx
    on asset_insurance_claims (company_name, claim_status, owner);
