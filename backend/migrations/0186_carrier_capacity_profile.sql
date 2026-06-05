alter table carriers add column if not exists equipment_count bigint;
alter table carriers add column if not exists available_capacity bigint;
alter table carriers add column if not exists recurring_capacity text;
alter table carriers add column if not exists seasonal_capacity text;
alter table carriers add column if not exists preferred_regions text;
alter table carriers add column if not exists capacity_notes text;

alter table carriers drop constraint if exists carriers_equipment_count_nonnegative;
alter table carriers add constraint carriers_equipment_count_nonnegative
    check (equipment_count is null or (equipment_count >= 0 and equipment_count <= 10000));

alter table carriers drop constraint if exists carriers_available_capacity_nonnegative;
alter table carriers add constraint carriers_available_capacity_nonnegative
    check (available_capacity is null or (available_capacity >= 0 and available_capacity <= 10000));

create index if not exists carriers_company_available_capacity_idx
    on carriers(company_name, available_capacity desc, updated_at desc, id desc)
    where available_capacity is not null;

create index if not exists carriers_company_preferred_regions_idx
    on carriers(company_name, lower(preferred_regions), updated_at desc, id desc)
    where preferred_regions is not null;
