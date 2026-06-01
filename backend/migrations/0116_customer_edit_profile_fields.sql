alter table customers add column if not exists service_level text;
alter table customers add column if not exists notes text;

create index if not exists customers_company_service_level_idx
    on customers (company_name, service_level)
    where service_level is not null;
