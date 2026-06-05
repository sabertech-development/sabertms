alter table assets add column if not exists lessor text;
alter table assets add column if not exists lease_start date;
alter table assets add column if not exists lease_end date;
alter table assets add column if not exists ownership_notes text;
alter table assets add column if not exists ownership_cost text;

alter table assets drop constraint if exists assets_ownership_type_valid;
alter table assets add constraint assets_ownership_type_valid
    check (
        ownership_type in (
            'owned',
            'leased',
            'carrier_owned',
            'customer_owned',
            'rented',
            'unknown'
        )
    );

alter table assets drop constraint if exists assets_lease_dates_ordered;
alter table assets add constraint assets_lease_dates_ordered
    check (lease_start is null or lease_end is null or lease_start <= lease_end);

create index if not exists assets_company_ownership_type_idx
    on assets(company_name, ownership_type);

create index if not exists assets_company_owner_idx
    on assets(company_name, owner)
    where owner is not null;

create index if not exists assets_company_lessor_idx
    on assets(company_name, lessor)
    where lessor is not null;
