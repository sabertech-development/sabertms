alter table contacts add column if not exists preferred_communication_method text;
alter table contacts add column if not exists active boolean not null default true;
alter table contacts add column if not exists do_not_contact boolean not null default false;

create index if not exists contacts_customer_company_idx
    on contacts(company_name, entity_id, active, do_not_contact)
    where entity_type = 'customer';

create index if not exists contacts_customer_role_idx
    on contacts(company_name, entity_id, lower(coalesce(role, '')))
    where entity_type = 'customer';
