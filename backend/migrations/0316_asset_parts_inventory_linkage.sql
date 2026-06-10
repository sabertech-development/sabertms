create table if not exists asset_parts_inventory_links (
    id uuid primary key,
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    maintenance_issue_id uuid not null references asset_maintenance_issues(id) on delete cascade,
    repair_order_id text not null,
    inventory_part_id uuid not null,
    part_number text not null,
    part_description text not null,
    requested_quantity integer not null default 0,
    allocated_quantity integer not null default 0,
    used_quantity integer not null default 0,
    returned_quantity integer not null default 0,
    unavailable_quantity integer not null default 0,
    status text not null,
    notes text,
    updated_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint asset_parts_inventory_repair_order_not_blank check (length(trim(repair_order_id)) > 0),
    constraint asset_parts_inventory_part_number_not_blank check (length(trim(part_number)) > 0),
    constraint asset_parts_inventory_quantities_non_negative check (
        requested_quantity >= 0 and allocated_quantity >= 0 and used_quantity >= 0 and
        returned_quantity >= 0 and unavailable_quantity >= 0
    ),
    constraint asset_parts_inventory_used_lte_allocated check (used_quantity <= allocated_quantity),
    constraint asset_parts_inventory_returned_lte_used check (returned_quantity <= used_quantity),
    constraint asset_parts_inventory_allocated_unavailable_lte_requested check ((allocated_quantity + unavailable_quantity) <= requested_quantity),
    constraint asset_parts_inventory_status_check check (status in ('requested', 'allocated', 'used', 'returned', 'unavailable', 'cancelled'))
);

create unique index if not exists asset_parts_inventory_company_asset_part_idx
    on asset_parts_inventory_links (company_name, asset_id, maintenance_issue_id, repair_order_id, inventory_part_id);

create index if not exists asset_parts_inventory_company_asset_status_idx
    on asset_parts_inventory_links (company_name, asset_id, status);

create index if not exists asset_parts_inventory_company_repair_order_idx
    on asset_parts_inventory_links (company_name, repair_order_id);

create index if not exists asset_parts_inventory_company_blocker_idx
    on asset_parts_inventory_links (company_name, asset_id)
    where status = 'unavailable' or unavailable_quantity > 0;
