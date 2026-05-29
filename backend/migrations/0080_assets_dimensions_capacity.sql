alter table assets add column if not exists length_inches integer;
alter table assets add column if not exists width_inches integer;
alter table assets add column if not exists height_inches integer;
alter table assets add column if not exists door_width_inches integer;
alter table assets add column if not exists door_height_inches integer;
alter table assets add column if not exists weight_capacity_lbs integer;
alter table assets add column if not exists pallet_capacity integer;
alter table assets add column if not exists volume_capacity_cuft integer;
alter table assets add column if not exists temperature_min_f integer;
alter table assets add column if not exists temperature_max_f integer;

alter table assets drop constraint if exists assets_length_inches_positive;
alter table assets add constraint assets_length_inches_positive
    check (length_inches is null or (length_inches > 0 and length_inches <= 1200));

alter table assets drop constraint if exists assets_width_inches_positive;
alter table assets add constraint assets_width_inches_positive
    check (width_inches is null or (width_inches > 0 and width_inches <= 144));

alter table assets drop constraint if exists assets_height_inches_positive;
alter table assets add constraint assets_height_inches_positive
    check (height_inches is null or (height_inches > 0 and height_inches <= 240));

alter table assets drop constraint if exists assets_door_width_inches_valid;
alter table assets add constraint assets_door_width_inches_valid
    check (
        door_width_inches is null
        or (
            door_width_inches > 0
            and door_width_inches <= 144
            and (width_inches is null or door_width_inches <= width_inches)
        )
    );

alter table assets drop constraint if exists assets_door_height_inches_valid;
alter table assets add constraint assets_door_height_inches_valid
    check (
        door_height_inches is null
        or (
            door_height_inches > 0
            and door_height_inches <= 240
            and (height_inches is null or door_height_inches <= height_inches)
        )
    );

alter table assets drop constraint if exists assets_weight_capacity_lbs_positive;
alter table assets add constraint assets_weight_capacity_lbs_positive
    check (weight_capacity_lbs is null or (weight_capacity_lbs > 0 and weight_capacity_lbs <= 200000));

alter table assets drop constraint if exists assets_pallet_capacity_positive;
alter table assets add constraint assets_pallet_capacity_positive
    check (pallet_capacity is null or (pallet_capacity > 0 and pallet_capacity <= 100));

alter table assets drop constraint if exists assets_volume_capacity_cuft_positive;
alter table assets add constraint assets_volume_capacity_cuft_positive
    check (volume_capacity_cuft is null or (volume_capacity_cuft > 0 and volume_capacity_cuft <= 20000));

alter table assets drop constraint if exists assets_temperature_range_valid;
alter table assets add constraint assets_temperature_range_valid
    check (
        temperature_min_f is null
        or temperature_max_f is null
        or temperature_min_f <= temperature_max_f
    );

create index if not exists assets_company_weight_capacity_idx
    on assets(company_name, weight_capacity_lbs)
    where weight_capacity_lbs is not null;

create index if not exists assets_company_length_idx
    on assets(company_name, length_inches)
    where length_inches is not null;
