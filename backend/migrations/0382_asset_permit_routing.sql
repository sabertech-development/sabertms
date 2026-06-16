-- Asset permit routing by lane and state.
-- Preserves tenant-scoped permit matching and assignment blocker evidence.

create table if not exists asset_permit_routing_rules (
    id uuid primary key default gen_random_uuid(),
    company_name text not null,
    asset_id uuid not null references assets(id) on delete cascade,
    asset_type text not null,
    lane text not null,
    state text not null,
    jurisdiction text not null,
    commodity text,
    size_class text,
    weight_lbs integer,
    required_permit_type text not null,
    permit_document_id text,
    missing_permit_blocker boolean not null default true,
    assignment_blocked boolean not null default true,
    owner text not null,
    notes text,
    updated_by_user_id uuid,
    updated_by text,
    updated_at timestamptz not null default now(),
    constraint asset_permit_routing_rules_company_not_blank
        check (length(trim(company_name)) > 0),
    constraint asset_permit_routing_rules_asset_type_not_blank
        check (length(trim(asset_type)) > 0),
    constraint asset_permit_routing_rules_lane_not_blank
        check (length(trim(lane)) > 0),
    constraint asset_permit_routing_rules_state_not_blank
        check (length(trim(state)) > 0),
    constraint asset_permit_routing_rules_jurisdiction_not_blank
        check (length(trim(jurisdiction)) > 0),
    constraint asset_permit_routing_rules_permit_not_blank
        check (length(trim(required_permit_type)) > 0),
    constraint asset_permit_routing_rules_owner_not_blank
        check (length(trim(owner)) > 0),
    constraint asset_permit_routing_rules_weight_non_negative
        check (weight_lbs is null or weight_lbs >= 0),
    constraint asset_permit_routing_rules_company_asset_unique
        unique (company_name, asset_id)
);

create index if not exists asset_permit_routing_rules_company_asset_idx
    on asset_permit_routing_rules (company_name, asset_id);

create index if not exists asset_permit_routing_rules_company_lane_state_idx
    on asset_permit_routing_rules (company_name, lane, state, jurisdiction, assignment_blocked);
