-- Shipper query indexes for directory, export, detail hydration, and search.
-- Keep company_name first on tenant-scoped indexes so Shipper list, export,
-- inspector, and rule section reads do not scan across tenants.

create extension if not exists pg_trgm;

alter table shippers add column if not exists appointment_required boolean;
alter table shippers add column if not exists last_pickup_at timestamptz;
alter table shippers add column if not exists risk_state text;

create index if not exists shippers_company_name_status_type_owner_idx
    on shippers(company_name, lower(name), status, shipper_type, owner, id);

create index if not exists shippers_company_linked_customer_idx
    on shippers(company_name, lower(coalesce(linked_customer, '')), lower(coalesce(linked_customers, '')), id)
    where linked_customer is not null or linked_customers is not null;

create index if not exists shippers_company_default_pickup_location_idx
    on shippers(company_name, lower(coalesce(primary_pickup_location, default_pickup_locations, '')), id)
    where primary_pickup_location is not null or default_pickup_locations is not null;

create index if not exists shippers_company_appointment_required_idx
    on shippers(company_name, appointment_required, updated_at desc, id)
    where appointment_required is not null;

create index if not exists shippers_company_last_pickup_idx
    on shippers(company_name, last_pickup_at desc nulls last, id);

create index if not exists shippers_company_updated_idx
    on shippers(company_name, updated_at desc, id);

create index if not exists shippers_company_risk_state_idx
    on shippers(company_name, risk_state, updated_at desc, id)
    where risk_state is not null and btrim(risk_state) <> '';

create index if not exists shippers_company_legal_name_search_idx
    on shippers using gin (company_name gin_trgm_ops, legal_name gin_trgm_ops)
    where legal_name is not null and btrim(legal_name) <> '';

create index if not exists shippers_company_dba_name_search_idx
    on shippers using gin (company_name gin_trgm_ops, dba_name gin_trgm_ops)
    where dba_name is not null and btrim(dba_name) <> '';

create index if not exists contacts_shipper_company_search_idx
    on contacts using gin (
        company_name gin_trgm_ops,
        name gin_trgm_ops,
        email gin_trgm_ops,
        phone gin_trgm_ops,
        role gin_trgm_ops
    )
    where entity_type = 'shipper';

create index if not exists shipper_pickup_locations_company_search_idx
    on shipper_pickup_locations using gin (
        company_name gin_trgm_ops,
        facility_name gin_trgm_ops,
        address gin_trgm_ops,
        pickup_instructions gin_trgm_ops
    )
    where active = true;

create index if not exists shipper_customer_links_company_search_idx
    on shipper_customer_links using gin (
        company_name gin_trgm_ops,
        customer_name gin_trgm_ops,
        customer_rule_profile gin_trgm_ops
    )
    where active = true;

create index if not exists shipper_commodity_rules_company_search_idx
    on shipper_commodity_rules using gin (
        company_name gin_trgm_ops,
        common_commodities gin_trgm_ops,
        restricted_commodities gin_trgm_ops,
        packaging_type gin_trgm_ops,
        notes gin_trgm_ops
    );

create index if not exists shippers_company_external_id_search_idx
    on shippers(company_name, lower(regexp_replace(coalesce(external_id, ''), '[^[:alnum:]]', '', 'g')), id)
    where external_id is not null and btrim(external_id) <> '';

create index if not exists shipper_document_requirements_company_missing_idx
    on shipper_document_requirements(company_name, shipper_id, updated_at desc)
    where pickup_bol_required
       or packing_list_required
       or po_required
       or pickup_confirmation_required
       or scale_ticket_required
       or temperature_log_required
       or seal_record_required
       or hazmat_papers_required
       or custom_shipper_documents is not null;

create index if not exists shipper_performance_snapshots_company_latest_idx
    on shipper_performance_snapshots(company_name, shipper_id, period_end desc nulls last, updated_at desc, id);

-- Expected query plans:
-- GET /api/shippers and GET /api/shippers/export should begin with a
-- company-scoped shippers index, then use the most selective name, status,
-- type, linked customer, default pickup location, owner, appointment-required,
-- last-pickup, updated, risk-state, or external-id predicate before residual
-- filtering. Inspector sections should hydrate contacts, pickup locations,
-- customer links, commodity rules, document requirements, and latest
-- performance snapshots through company-first indexes by shipper_id.
--
-- Pagination performance:
-- directory and export pagination is expected to stay bounded by route limit
-- and cursor controls. Sort indexes include updated_at, last_pickup_at, or id
-- as deterministic tie breakers so common list views do not require full
-- tenant scans. Text search indexes are intended for narrowed search terms,
-- not unbounded export scans.
--
-- Rollback: drop only the indexes in this migration if a query-plan regression
-- is detected. The additive appointment_required, last_pickup_at, and
-- risk_state columns are intentionally retained unless a full Shipper query
-- metadata rollback is approved.
