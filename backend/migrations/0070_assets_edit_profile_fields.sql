alter table assets add column if not exists current_location text;
alter table assets add column if not exists assigned_driver text;
alter table assets add column if not exists assigned_carrier text;
alter table assets add column if not exists current_load text;
alter table assets add column if not exists equipment_type text;
alter table assets add column if not exists vin_or_serial text;
alter table assets add column if not exists plate text;
alter table assets add column if not exists compliance_flags text;
alter table assets add column if not exists maintenance_due text;
alter table assets add column if not exists last_inspection text;
alter table assets add column if not exists last_movement text;
alter table assets add column if not exists risk_flags text;
alter table assets add column if not exists plate_state text;
alter table assets add column if not exists make text;
alter table assets add column if not exists model text;
alter table assets add column if not exists year text;
alter table assets add column if not exists dimensions text;
alter table assets add column if not exists weight_capacity text;
alter table assets add column if not exists capabilities text;
alter table assets add column if not exists lessor text;
alter table assets add column if not exists notes text;
alter table assets add column if not exists ownership_cost text;
alter table assets add column if not exists ownership_notes text;

create index if not exists assets_company_updated_idx
    on assets(company_name, updated_at desc);

create index if not exists assets_company_assigned_driver_idx
    on assets(company_name, assigned_driver)
    where assigned_driver is not null;
