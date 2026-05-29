alter table locations add column if not exists location_type text;
alter table locations add column if not exists status text;
alter table locations add column if not exists status_reason text;
alter table locations add column if not exists address text;
alter table locations add column if not exists original_address text;
alter table locations add column if not exists normalized_address text;
alter table locations add column if not exists address_validation_state text;
alter table locations add column if not exists address_correction_required boolean not null default false;
alter table locations add column if not exists address_correction_route text;
alter table locations add column if not exists address_validation_errors text[];
alter table locations add column if not exists latitude double precision;
alter table locations add column if not exists longitude double precision;
alter table locations add column if not exists geocode_confidence double precision;
alter table locations add column if not exists geocode_source text;
alter table locations add column if not exists geocoded_at timestamptz;
alter table locations add column if not exists geocode_state text;
alter table locations add column if not exists geocode_required boolean not null default true;
alter table locations add column if not exists timezone text;
alter table locations add column if not exists timezone_source text;
alter table locations add column if not exists timezone_state text;
alter table locations add column if not exists timezone_required boolean not null default true;
alter table locations add column if not exists timezone_override_reason text;
alter table locations add column if not exists primary_contact text;
alter table locations add column if not exists after_hours_contact text;
alter table locations add column if not exists dispatch_instructions text;
alter table locations add column if not exists restricted_instructions text;
alter table locations add column if not exists owner text;
alter table locations add column if not exists linked_customer_ids uuid[];
alter table locations add column if not exists linked_carrier_ids uuid[];

create index if not exists locations_company_status_idx on locations(company_name, status);
create index if not exists locations_company_type_idx on locations(company_name, location_type);
create index if not exists locations_company_owner_idx on locations(company_name, owner);
create index if not exists locations_company_address_state_idx on locations(company_name, address_validation_state);
create index if not exists locations_company_normalized_address_idx on locations(company_name, normalized_address);
create index if not exists locations_company_geocode_state_idx on locations(company_name, geocode_state);
create index if not exists locations_company_geocode_required_idx on locations(company_name, geocode_required);
create index if not exists locations_company_timezone_state_idx on locations(company_name, timezone_state);
create index if not exists contacts_company_location_idx
    on contacts(company_name, entity_id)
    where entity_type = 'location';

create table if not exists location_duplicate_reviews (
    id uuid primary key,
    company_name text not null,
    location_id uuid not null,
    candidate_location_id uuid not null,
    action text not null,
    reason text,
    score integer not null default 0,
    match_reasons text[] not null default '{}',
    reviewed_by text,
    reviewed_at timestamptz not null default now()
);

create index if not exists location_duplicate_reviews_company_location_idx
    on location_duplicate_reviews(company_name, location_id, candidate_location_id);

create table if not exists location_merges (
    id uuid primary key,
    company_name text not null,
    retained_location_id uuid not null,
    duplicate_location_id uuid not null,
    reason text not null,
    impact jsonb not null default '{}'::jsonb,
    merged_by text,
    merged_at timestamptz not null default now(),
    irreversible boolean not null default true
);

create index if not exists location_merges_company_retained_idx
    on location_merges(company_name, retained_location_id, duplicate_location_id);
