alter table customers add column if not exists status_reason text;
alter table customers add column if not exists load_creation_blocked boolean not null default false;

update customers
set load_creation_blocked = true
where lower(coalesce(status, '')) = 'blocked';

create index if not exists customers_company_load_creation_blocked_idx
    on customers (company_name, load_creation_blocked)
    where load_creation_blocked = true;
