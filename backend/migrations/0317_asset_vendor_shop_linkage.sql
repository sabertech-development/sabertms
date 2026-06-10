create table if not exists asset_vendor_shop_links (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    maintenance_issue_id uuid not null references asset_maintenance_issues(id) on delete cascade,
    repair_order_id text not null,
    vendor_id uuid not null,
    vendor_name text not null,
    shop_location_id uuid,
    shop_location_name text not null,
    contact_name text not null,
    contact_phone text,
    contact_email text,
    terminal text,
    asset_type text,
    status text not null default 'active',
    estimate_amount double precision,
    invoice_number text,
    performance_score double precision not null default 0,
    preferred boolean not null default false,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_vendor_shop_repair_order_not_blank check (length(trim(repair_order_id)) > 0),
    constraint asset_vendor_shop_vendor_name_not_blank check (length(trim(vendor_name)) > 0),
    constraint asset_vendor_shop_location_name_not_blank check (length(trim(shop_location_name)) > 0),
    constraint asset_vendor_shop_contact_not_blank check (length(trim(contact_name)) > 0),
    constraint asset_vendor_shop_estimate_non_negative check (estimate_amount is null or estimate_amount >= 0),
    constraint asset_vendor_shop_performance_range check (performance_score >= 0 and performance_score <= 100),
    constraint asset_vendor_shop_preference_scope check (preferred = false or terminal is not null or asset_type is not null),
    constraint asset_vendor_shop_status_check check (status in ('preferred', 'active', 'estimating', 'assigned', 'invoiced', 'inactive', 'blocked'))
);

create unique index if not exists asset_vendor_shop_company_asset_issue_vendor_idx
    on asset_vendor_shop_links (company_name, asset_id, maintenance_issue_id, repair_order_id, vendor_id);

create index if not exists asset_vendor_shop_company_asset_status_idx
    on asset_vendor_shop_links (company_name, asset_id, status);

create index if not exists asset_vendor_shop_company_repair_order_idx
    on asset_vendor_shop_links (company_name, repair_order_id);

create index if not exists asset_vendor_shop_company_preferred_idx
    on asset_vendor_shop_links (company_name, terminal, asset_type)
    where preferred = true;
