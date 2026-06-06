-- Location query indexes for directory, export, detail hydration, and search.
--
-- These indexes are additive and company-prefixed so tenant scope is always the
-- leading predicate. They are intentionally not CONCURRENTLY because migrations
-- run through the normal migration transaction in this repository.

create extension if not exists pg_trgm;

create index if not exists locations_query_company_updated_idx
    on locations (company_name, updated_at desc, id);

create index if not exists locations_query_company_name_idx
    on locations (company_name, lower(name), id);

create index if not exists locations_query_company_type_idx
    on locations (company_name, location_type, updated_at desc, id)
    where location_type is not null;

create index if not exists locations_query_company_status_idx
    on locations (company_name, status, updated_at desc, id);

create index if not exists locations_query_company_city_state_idx
    on locations (company_name, lower(city), lower(state), updated_at desc, id)
    where city is not null or state is not null;

create index if not exists locations_query_company_state_idx
    on locations (company_name, lower(state), updated_at desc, id)
    where state is not null;

create index if not exists locations_query_company_postal_code_idx
    on locations (company_name, postal_code, updated_at desc, id)
    where postal_code is not null;

create index if not exists locations_query_company_timezone_idx
    on locations (company_name, timezone, updated_at desc, id)
    where timezone is not null;

create index if not exists locations_query_company_owner_idx
    on locations (company_name, lower(owner), updated_at desc, id)
    where owner is not null;

create index if not exists locations_query_company_geocode_state_idx
    on locations (company_name, geocode_state, geocode_required, updated_at desc, id)
    where geocode_state is not null or geocode_required = true;

create index if not exists locations_query_company_geofence_missing_idx
    on locations (company_name, geofence_enabled, geofence_radius_meters, updated_at desc, id);

create index if not exists locations_query_linked_customer_ids_gin
    on locations using gin (linked_customer_ids);

create index if not exists locations_query_linked_carrier_ids_gin
    on locations using gin (linked_carrier_ids);

create index if not exists locations_search_name_trgm_idx
    on locations using gin (lower(name) gin_trgm_ops);

create index if not exists locations_search_address_trgm_idx
    on locations using gin (lower(coalesce(address, '') || ' ' || coalesce(normalized_address, '')) gin_trgm_ops);

create index if not exists locations_search_city_trgm_idx
    on locations using gin (lower(coalesce(city, '')) gin_trgm_ops);

create index if not exists locations_search_state_trgm_idx
    on locations using gin (lower(coalesce(state, '')) gin_trgm_ops);

create index if not exists locations_search_postal_code_trgm_idx
    on locations using gin (lower(coalesce(postal_code, '')) gin_trgm_ops);

create index if not exists contacts_location_search_trgm_idx
    on contacts using gin (lower(coalesce(name, '') || ' ' || coalesce(email, '') || ' ' || coalesce(phone, '') || ' ' || coalesce(role, '')) gin_trgm_ops)
    where entity_type = 'location';

create index if not exists contacts_location_company_entity_idx
    on contacts (company_name, entity_id, active, updated_at desc, id)
    where entity_type = 'location';

create index if not exists location_customer_links_query_location_idx
    on location_customer_links (company_name, location_id, active, updated_at desc, customer_id);

create index if not exists location_customer_links_query_customer_idx
    on location_customer_links (company_name, customer_id, active, updated_at desc, location_id);

create index if not exists location_carrier_links_query_location_idx
    on location_carrier_links (company_name, location_id, active, updated_at desc, carrier_id);

create index if not exists location_carrier_links_query_carrier_idx
    on location_carrier_links (company_name, carrier_id, active, updated_at desc, location_id);

create index if not exists location_document_links_query_location_idx
    on location_document_links (company_name, location_id, location_document_type, updated_at desc, document_id);

create index if not exists location_hours_query_missing_idx
    on location_hours (company_name, location_id, updated_at desc);

create index if not exists location_appointment_rules_query_required_idx
    on location_appointment_rules (company_name, appointment_required, updated_at desc, location_id);

create index if not exists location_access_rules_query_dock_idx
    on location_access_rules (company_name, dock_count, updated_at desc, location_id)
    where dock_count is not null;

create index if not exists location_block_records_query_active_idx
    on location_block_records (company_name, location_id, effective_date desc, created_at desc)
    where active = true;

create index if not exists location_review_records_query_active_idx
    on location_review_records (company_name, owner, due_date, created_at desc, location_id)
    where active = true and review_state = 'needs_review';

create index if not exists location_archive_records_query_active_idx
    on location_archive_records (company_name, archived_at desc, location_id)
    where active = true and archive_state = 'active';

create index if not exists customers_location_search_name_idx
    on customers (company_name, lower(name), id);

create index if not exists customers_location_search_name_trgm_idx
    on customers using gin (lower(name) gin_trgm_ops);

create index if not exists carriers_location_search_name_idx
    on carriers (company_name, lower(name), id);

create index if not exists carriers_location_search_name_trgm_idx
    on carriers using gin (lower(name) gin_trgm_ops);

-- Expected query plans:
-- 1. GET /api/locations and GET /api/locations/export should begin with a
--    company-scoped locations index, then use the most selective name, type,
--    status, city, state, postal code, timezone, owner, customer link, carrier
--    link, geocode, geofence, or updated-order predicate before residual
--    filtering.
-- 2. Search should use trigram indexes for facility name, address, city, state,
--    postal code, location contacts, customer names, and carrier names while
--    still retaining company scope through the surrounding joins.
-- 3. Detail hydration for contacts, hours, calendars, appointment rules, access
--    rules, geofences, documents, linked customers, linked carriers, workflow
--    records, notes, and audit events should use company-first child indexes by
--    location_id.
-- 4. Pagination performance is expected to stay bounded by route limit and
--    cursor. Sort indexes include updated_at or id tie breakers so common
--    directory and export pages do not require full tenant scans.
--
-- Rollback notes:
-- Drop only the indexes in this file if query plans regress. Do not drop
-- Location tables or company_name columns as part of an index rollback.
