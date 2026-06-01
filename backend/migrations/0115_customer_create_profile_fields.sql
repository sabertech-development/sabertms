alter table customers add column if not exists legal_name text;
alter table customers add column if not exists dba_name text;
alter table customers add column if not exists account_owner text;
alter table customers add column if not exists customer_type text;
alter table customers add column if not exists primary_contact text;
alter table customers add column if not exists billing_contact text;
alter table customers add column if not exists billing_address text;
alter table customers add column if not exists shipping_defaults text;
alter table customers add column if not exists payment_terms text;
alter table customers add column if not exists credit_status text;
alter table customers add column if not exists credit_limit text;
alter table customers add column if not exists ar_balance text;
alter table customers add column if not exists setup_completeness text;

update customers
set legal_name = coalesce(legal_name, name)
where legal_name is null;

create index if not exists customers_company_lower_name_idx
    on customers(company_name, lower(name))
    where company_name is not null;

create index if not exists customers_company_account_owner_idx
    on customers(company_name, account_owner);

create index if not exists customers_company_customer_type_idx
    on customers(company_name, customer_type);
