alter table customers
    add column if not exists ar_balance_reference text,
    add column if not exists credit_hold_reason text;

create index if not exists idx_customers_credit_status_company
    on customers (company_name, credit_status)
    where credit_status is not null;
