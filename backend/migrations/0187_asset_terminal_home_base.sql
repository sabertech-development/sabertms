alter table assets add column if not exists home_base text;
alter table assets add column if not exists yard text;
alter table assets add column if not exists operating_region text;

create index if not exists assets_company_home_base_idx
    on assets(company_name, home_base)
    where home_base is not null;

create index if not exists assets_company_yard_idx
    on assets(company_name, yard)
    where yard is not null;

create index if not exists assets_company_operating_region_idx
    on assets(company_name, operating_region)
    where operating_region is not null;
