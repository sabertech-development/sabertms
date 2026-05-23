create extension if not exists pg_trgm;

create table if not exists documents (
    id uuid primary key,
    entity_type text not null,
    entity_id uuid,
    file_name text not null,
    document_type text not null,
    status text not null default 'active',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists messages (
    id uuid primary key,
    entity_type text not null,
    entity_id uuid,
    subject text not null,
    body text not null,
    channel text not null,
    status text not null default 'open',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists tasks (
    id uuid primary key,
    entity_type text not null,
    entity_id uuid,
    title text not null,
    status text not null default 'open',
    assigned_user_id uuid references users(id),
    due_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists invoices (
    id uuid primary key,
    invoice_number text not null unique,
    load_id uuid references loads(id),
    customer_id uuid references customers(id),
    status text not null default 'draft',
    total_amount numeric(12, 2) not null default 0,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists loads_load_number_trgm_idx on loads using gin (load_number gin_trgm_ops);
create index if not exists loads_status_btree_idx on loads(status);
create index if not exists loads_updated_at_btree_idx on loads(updated_at);
create index if not exists loads_customer_id_btree_idx on loads(customer_id);
create index if not exists loads_origin_location_id_btree_idx on loads(origin_location_id);
create index if not exists loads_destination_location_id_btree_idx on loads(destination_location_id);

create index if not exists load_events_created_at_btree_idx on load_events(created_at);
create index if not exists load_events_event_type_btree_idx on load_events(event_type);
create index if not exists load_events_actor_user_id_btree_idx on load_events(actor_user_id);

create index if not exists customers_name_trgm_idx on customers using gin (name gin_trgm_ops);
create index if not exists customers_email_trgm_idx on customers using gin (email gin_trgm_ops);
create index if not exists customers_phone_trgm_idx on customers using gin (phone gin_trgm_ops);
create index if not exists customers_status_btree_idx on customers(status);
create index if not exists customers_updated_at_btree_idx on customers(updated_at);

create index if not exists carriers_name_trgm_idx on carriers using gin (name gin_trgm_ops);
create index if not exists carriers_email_trgm_idx on carriers using gin (email gin_trgm_ops);
create index if not exists carriers_phone_trgm_idx on carriers using gin (phone gin_trgm_ops);
create index if not exists carriers_mc_number_trgm_idx on carriers using gin (mc_number gin_trgm_ops);
create index if not exists carriers_dot_number_trgm_idx on carriers using gin (dot_number gin_trgm_ops);
create index if not exists carriers_status_btree_idx on carriers(status);
create index if not exists carriers_updated_at_btree_idx on carriers(updated_at);

create index if not exists locations_name_trgm_idx on locations using gin (name gin_trgm_ops);
create index if not exists locations_city_trgm_idx on locations using gin (city gin_trgm_ops);
create index if not exists locations_state_trgm_idx on locations using gin (state gin_trgm_ops);
create index if not exists locations_postal_code_trgm_idx on locations using gin (postal_code gin_trgm_ops);
create index if not exists locations_country_btree_idx on locations(country);
create index if not exists locations_updated_at_btree_idx on locations(updated_at);

create index if not exists contacts_name_trgm_idx on contacts using gin (name gin_trgm_ops);
create index if not exists contacts_email_trgm_idx on contacts using gin (email gin_trgm_ops);
create index if not exists contacts_phone_trgm_idx on contacts using gin (phone gin_trgm_ops);
create index if not exists contacts_role_trgm_idx on contacts using gin (role gin_trgm_ops);
create index if not exists contacts_updated_at_btree_idx on contacts(updated_at);

create index if not exists documents_file_name_trgm_idx on documents using gin (file_name gin_trgm_ops);
create index if not exists documents_document_type_btree_idx on documents(document_type);
create index if not exists documents_status_btree_idx on documents(status);
create index if not exists documents_entity_btree_idx on documents(entity_type, entity_id);
create index if not exists documents_updated_at_btree_idx on documents(updated_at);

create index if not exists messages_subject_trgm_idx on messages using gin (subject gin_trgm_ops);
create index if not exists messages_body_trgm_idx on messages using gin (body gin_trgm_ops);
create index if not exists messages_channel_btree_idx on messages(channel);
create index if not exists messages_status_btree_idx on messages(status);
create index if not exists messages_entity_btree_idx on messages(entity_type, entity_id);
create index if not exists messages_updated_at_btree_idx on messages(updated_at);

create index if not exists tasks_title_trgm_idx on tasks using gin (title gin_trgm_ops);
create index if not exists tasks_status_btree_idx on tasks(status);
create index if not exists tasks_entity_btree_idx on tasks(entity_type, entity_id);
create index if not exists tasks_assigned_user_id_btree_idx on tasks(assigned_user_id);
create index if not exists tasks_due_at_btree_idx on tasks(due_at);
create index if not exists tasks_updated_at_btree_idx on tasks(updated_at);

create index if not exists invoices_invoice_number_trgm_idx on invoices using gin (invoice_number gin_trgm_ops);
create index if not exists invoices_status_btree_idx on invoices(status);
create index if not exists invoices_load_id_btree_idx on invoices(load_id);
create index if not exists invoices_customer_id_btree_idx on invoices(customer_id);
create index if not exists invoices_updated_at_btree_idx on invoices(updated_at);
