-- Customer portal access model.
--
-- Stores tenant-scoped customer portal users and the customer-owned record
-- classes they may see. Mutations are owned by the Customers API.

create table if not exists customer_portal_users (
    id uuid primary key,
    company_name text not null,
    customer_id uuid not null references customers(id) on delete cascade,
    email text not null,
    display_name text,
    status text not null default 'active',
    visible_loads boolean not null default false,
    visible_documents boolean not null default false,
    visible_invoices boolean not null default false,
    visible_tenders boolean not null default false,
    visible_tracking boolean not null default false,
    notes text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint customer_portal_users_status_check check (status in ('active', 'invited', 'suspended', 'disabled'))
);

create index if not exists customer_portal_users_company_customer_idx
    on customer_portal_users(company_name, customer_id);

create unique index if not exists customer_portal_users_company_customer_email_idx
    on customer_portal_users(company_name, customer_id, lower(email));
