-- Carrier query indexes for directory, detail, export, duplicate detection, and
-- related section hydration. Keep company_name first on tenant-scoped indexes.

create extension if not exists pg_trgm;

alter table load_events add column if not exists company_name text;

create index if not exists carriers_company_status_owner_updated_idx
    on carriers(company_name, status, owner, updated_at desc, id);

create index if not exists carriers_company_name_updated_idx
    on carriers(company_name, lower(name), updated_at desc, id);

create index if not exists carriers_company_mc_number_idx
    on carriers(company_name, lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g')), id)
    where mc_number is not null and btrim(mc_number) <> '';

create index if not exists carriers_company_dot_number_idx
    on carriers(company_name, lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g')), id)
    where dot_number is not null and btrim(dot_number) <> '';

create index if not exists carriers_company_scac_idx
    on carriers(company_name, lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g')), id)
    where scac is not null and btrim(scac) <> '';

create index if not exists carriers_company_legal_name_trgm_idx
    on carriers using gin (company_name gin_trgm_ops, name gin_trgm_ops);

create index if not exists carriers_company_dba_name_trgm_idx
    on carriers using gin (company_name gin_trgm_ops, dba_name gin_trgm_ops)
    where dba_name is not null and btrim(dba_name) <> '';

create index if not exists carriers_company_equipment_search_trgm_idx
    on carriers using gin (
        company_name gin_trgm_ops,
        equipment_offered gin_trgm_ops,
        operating_regions gin_trgm_ops,
        preferred_regions gin_trgm_ops,
        capacity_notes gin_trgm_ops
    );

create index if not exists contacts_carrier_company_search_idx
    on contacts using gin (company_name gin_trgm_ops, name gin_trgm_ops, email gin_trgm_ops, phone gin_trgm_ops, role gin_trgm_ops)
    where entity_type = 'carrier';

create index if not exists carrier_lanes_company_search_idx
    on carrier_lanes using gin (company_name gin_trgm_ops, origin gin_trgm_ops, destination gin_trgm_ops, pricing_notes gin_trgm_ops, service_restrictions gin_trgm_ops)
    where active = true;

create index if not exists carrier_lanes_company_region_search_idx
    on carrier_lanes using gin (company_name gin_trgm_ops, region gin_trgm_ops, seasonal_notes gin_trgm_ops)
    where active = true and region is not null;

create index if not exists carrier_compliance_company_status_idx
    on carrier_compliance(company_name, authority_status, safety_rating, w9_on_file, carrier_agreement_on_file, carrier_id);

create index if not exists carrier_compliance_company_insurance_expiration_idx
    on carrier_compliance(company_name, insurance_expiration, carrier_id)
    where insurance_expiration is not null;

create index if not exists carrier_insurance_policies_company_expiration_idx
    on carrier_insurance_policies(company_name, expiration_date, verification_state, carrier_id)
    where expiration_date is not null;

create index if not exists carrier_authority_verifications_company_safety_idx
    on carrier_authority_verifications(company_name, safety_rating, authority_status, operating_status, carrier_id);

create index if not exists load_events_carrier_last_load_idx
    on load_events(company_name, (event_data ->> 'carrier_id'), created_at desc, load_id)
    where event_data ? 'carrier_id';

-- Query plan expectations:
-- GET /api/carriers and GET /api/carriers/export should begin with a
-- company-scoped carriers index, then apply the most selective status, owner,
-- name, MC, DOT, SCAC, compliance, insurance, safety, updated, or last-load
-- predicate before residual text filtering. Contact, lane, region, equipment,
-- compliance, insurance, authority, and load-event lateral reads should use
-- their company-first indexes by carrier_id or normalized search token.
--
-- Pagination performance:
-- list/export pagination is expected to remain bounded by route limit and
-- cursor controls. Sort indexes include updated_at or last_load_at plus id as a
-- deterministic tie breaker so page transitions do not require full tenant
-- scans for common directory and export views.
--
-- Rollback: drop only the indexes in this migration if a query-plan regression
-- is detected. No data table or column is removed by this migration.
