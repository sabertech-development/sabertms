create index if not exists contacts_company_location_idx
    on contacts(company_name, entity_id)
    where entity_type = 'location';
