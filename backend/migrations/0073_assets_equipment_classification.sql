alter table assets add column if not exists operational_capabilities text;

update assets
set operational_capabilities = case lower(coalesce(equipment_class, ''))
    when 'tractor' then 'power_unit road_tractor'
    when 'trailer' then 'trailer dry_freight'
    when 'box_truck' then 'power_unit cargo_box'
    when 'reefer' then 'trailer temperature_controlled'
    when 'chassis' then 'intermodal container_mount'
    when 'container' then 'intermodal cargo_container'
    when 'dolly' then 'trailer_converter'
    when 'straight_truck' then 'power_unit cargo_box'
    when 'sprinter' then 'expedite small_parcel'
    when 'flatbed' then 'open_deck oversized_ready'
    when 'tanker' then 'bulk_liquid sealed_tank'
    when 'other' then 'manual_review'
    else operational_capabilities
end
where operational_capabilities is null;

create index if not exists assets_company_equipment_class_idx
    on assets(company_name, equipment_class);

create index if not exists assets_company_equipment_type_idx
    on assets(company_name, equipment_type);
