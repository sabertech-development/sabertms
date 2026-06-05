alter table carriers add column if not exists carrier_equipment_profile text[] not null default '{}';

alter table carriers drop constraint if exists carriers_equipment_profile_supported;
alter table carriers add constraint carriers_equipment_profile_supported
    check (
        carrier_equipment_profile <@ array[
            'dry_van',
            'reefer',
            'flatbed',
            'step_deck',
            'power_only',
            'box_truck',
            'sprinter',
            'container_chassis',
            'hazmat_capable',
            'team_capable',
            'liftgate',
            'pallet_jack',
            'temperature_controlled',
            'high_value_capable'
        ]::text[]
    );

create index if not exists carriers_company_equipment_profile_gin_idx
    on carriers using gin(carrier_equipment_profile);
