-- Customer index coverage for list, search, and pagination surfaces.
--
-- Expected query plans:
-- 1. Customer list pages filter by company_name, optional state fields, and
--    order by lower(name), id. The planner should use a company-prefixed btree
--    index, then return rows in keyset order without a full table sort.
-- 2. Name, DBA, contact, city/state, and external identifier searches use
--    pg_trgm GIN indexes for ILIKE '%term%' predicates after tenant filtering.
-- 3. Status, owner, credit status, EDI state, and risk state dashboards use
--    narrow company-prefixed partial indexes ordered by updated_at desc, id.
--
-- Pagination performance verification:
-- Run EXPLAIN (ANALYZE, BUFFERS) in staging with a representative tenant and
-- verify list queries are index scans or bitmap index scans, avoid sequential
-- scans on customers/contacts/locations for selective searches, and keep page
-- fetches bounded by LIMIT using (lower(name), id) or (updated_at, id) keys.

create extension if not exists pg_trgm;

alter table customers
    add column if not exists legal_name text,
    add column if not exists dba_name text,
    add column if not exists account_owner text,
    add column if not exists external_identifiers text[] not null default '{}',
    add column if not exists edi_state text,
    add column if not exists risk_state text;

create index if not exists customers_company_name_status_owner_updated_idx
    on customers (
        company_name,
        lower(name),
        status,
        account_owner,
        updated_at desc,
        id
    );

create index if not exists customers_company_status_updated_idx
    on customers (company_name, status, updated_at desc, id);

create index if not exists customers_company_owner_updated_idx
    on customers (company_name, account_owner, updated_at desc, id)
    where account_owner is not null;

create index if not exists customers_company_credit_status_updated_idx
    on customers (company_name, credit_status, updated_at desc, id)
    where credit_status is not null;

create index if not exists customers_company_edi_state_updated_idx
    on customers (company_name, edi_state, updated_at desc, id)
    where edi_state is not null;

create index if not exists customers_company_risk_state_updated_idx
    on customers (company_name, risk_state, updated_at desc, id)
    where risk_state is not null;

create index if not exists customers_company_updated_pagination_idx
    on customers (company_name, updated_at desc, id);

create index if not exists customers_company_name_pagination_idx
    on customers (company_name, lower(name), id);

create index if not exists customers_search_name_trgm_idx
    on customers using gin (lower(name) gin_trgm_ops);

create index if not exists customers_search_legal_name_trgm_idx
    on customers using gin (lower(legal_name) gin_trgm_ops)
    where legal_name is not null;

create index if not exists customers_search_dba_trgm_idx
    on customers using gin (lower(dba_name) gin_trgm_ops)
    where dba_name is not null;

create index if not exists customers_search_external_ref_trgm_idx
    on customers using gin (lower(external_ref) gin_trgm_ops)
    where external_ref is not null;

create index if not exists customers_search_external_identifiers_idx
    on customers using gin (external_identifiers);

create index if not exists contacts_customer_search_trgm_idx
    on contacts using gin (
        lower(
            coalesce(name, '') || ' ' ||
            coalesce(email, '') || ' ' ||
            coalesce(phone, '') || ' ' ||
            coalesce(role, '')
        ) gin_trgm_ops
    )
    where entity_type = 'customer';

create index if not exists contacts_customer_entity_active_idx
    on contacts (company_name, entity_id, active, updated_at desc, id)
    where entity_type = 'customer';

create index if not exists locations_customer_city_state_search_idx
    on locations using gin (
        lower(
            coalesce(name, '') || ' ' ||
            coalesce(city, '') || ' ' ||
            coalesce(state, '') || ' ' ||
            coalesce(postal_code, '')
        ) gin_trgm_ops
    )
    where entity_type = 'customer';

create index if not exists locations_customer_city_state_pagination_idx
    on locations (company_name, lower(city), lower(state), updated_at desc, id)
    where entity_type = 'customer';

create index if not exists locations_customer_linked_city_state_idx
    on locations using gin (linked_customer_ids);
