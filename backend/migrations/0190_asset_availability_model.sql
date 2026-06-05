-- Asset availability model for dispatch, load assignment, and inspector workflows.

alter table assets
    add column if not exists available_now boolean not null default true,
    add column if not exists available_after timestamptz,
    add column if not exists next_planned_load text,
    add column if not exists out_of_service_reason text,
    add column if not exists maintenance_hold boolean not null default false,
    add column if not exists compliance_hold boolean not null default false,
    add column if not exists dispatch_hold boolean not null default false,
    add column if not exists location_confidence text,
    add column if not exists last_known_location text;

create index if not exists assets_company_available_now_idx
    on assets (company_name, available_now);

create index if not exists assets_company_available_after_idx
    on assets (company_name, available_after);

create index if not exists assets_company_current_load_idx
    on assets (company_name, current_load)
    where current_load is not null;

create index if not exists assets_company_next_planned_load_idx
    on assets (company_name, next_planned_load)
    where next_planned_load is not null;

create index if not exists assets_company_maintenance_hold_idx
    on assets (company_name, maintenance_hold)
    where maintenance_hold is true;

create index if not exists assets_company_compliance_hold_idx
    on assets (company_name, compliance_hold)
    where compliance_hold is true;

create index if not exists assets_company_dispatch_hold_idx
    on assets (company_name, dispatch_hold)
    where dispatch_hold is true;

create index if not exists assets_company_location_confidence_idx
    on assets (company_name, location_confidence)
    where location_confidence is not null;
