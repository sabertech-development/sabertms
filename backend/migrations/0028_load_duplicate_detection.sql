alter table loads drop constraint if exists loads_load_number_key;

create unique index if not exists loads_company_load_number_unique_idx
    on loads(coalesce(company_name, ''), lower(load_number));
