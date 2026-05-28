alter table assets add column if not exists reefer_capable boolean not null default false;
alter table assets add column if not exists hazmat_capable boolean not null default false;
alter table assets add column if not exists liftgate boolean not null default false;
alter table assets add column if not exists pallet_jack boolean not null default false;
alter table assets add column if not exists straps boolean not null default false;
alter table assets add column if not exists e_track boolean not null default false;
alter table assets add column if not exists team_capable boolean not null default false;
alter table assets add column if not exists temperature_controlled boolean not null default false;
alter table assets add column if not exists high_value_capable boolean not null default false;
alter table assets add column if not exists oversized_capable boolean not null default false;

update assets
set reefer_capable = true,
    temperature_controlled = true
where lower(coalesce(equipment_class, '')) = 'reefer';

update assets
set oversized_capable = true
where lower(coalesce(equipment_class, '')) = 'flatbed';

create index if not exists assets_company_reefer_capable_idx
    on assets(company_name, reefer_capable)
    where reefer_capable = true;

create index if not exists assets_company_hazmat_capable_idx
    on assets(company_name, hazmat_capable)
    where hazmat_capable = true;
