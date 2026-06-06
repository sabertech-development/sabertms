-- Asset query indexes for directory, export, detail hydration, and search.
-- Keep company_name first on tenant-scoped indexes so Assets list, export,
-- inspector, and workflow reads do not scan across tenants.

create extension if not exists pg_trgm;

create index if not exists assets_company_unit_number_updated_idx
    on assets(company_name, lower(unit_number), updated_at desc, id);

create index if not exists assets_company_status_type_terminal_owner_idx
    on assets(company_name, status, asset_type, terminal, owner, updated_at desc, id);

create index if not exists assets_company_equipment_status_idx
    on assets(company_name, lower(coalesce(equipment_type, equipment_class, '')), status, id);

create index if not exists assets_company_vin_serial_idx
    on assets(company_name, lower(regexp_replace(coalesce(vin_or_serial, ''), '[^[:alnum:]]', '', 'g')), id)
    where vin_or_serial is not null and btrim(vin_or_serial) <> '';

create index if not exists assets_company_plate_idx
    on assets(company_name, lower(regexp_replace(coalesce(plate, ''), '[^[:alnum:]]', '', 'g')), plate_state, id)
    where plate is not null and btrim(plate) <> '';

create index if not exists assets_company_updated_id_idx
    on assets(company_name, updated_at desc, id);

create index if not exists assets_company_current_load_idx2
    on assets(company_name, current_load, updated_at desc, id)
    where current_load is not null and btrim(current_load) <> '';

create index if not exists assets_company_assignment_search_idx
    on assets(company_name, lower(coalesce(assigned_carrier, '')), lower(coalesce(assigned_driver, '')), id)
    where assigned_carrier is not null or assigned_driver is not null;

create index if not exists assets_company_location_search_idx
    on assets using gin (
        company_name gin_trgm_ops,
        current_location gin_trgm_ops,
        last_known_location gin_trgm_ops,
        terminal gin_trgm_ops,
        operating_region gin_trgm_ops
    );

create index if not exists assets_company_unit_search_idx
    on assets using gin (company_name gin_trgm_ops, unit_number gin_trgm_ops);

create index if not exists assets_company_vin_plate_search_idx
    on assets using gin (
        company_name gin_trgm_ops,
        vin_or_serial gin_trgm_ops,
        plate gin_trgm_ops
    )
    where vin_or_serial is not null or plate is not null;

create index if not exists assets_company_terminal_owner_search_idx
    on assets using gin (
        company_name gin_trgm_ops,
        terminal gin_trgm_ops,
        owner gin_trgm_ops,
        assigned_carrier gin_trgm_ops,
        assigned_driver gin_trgm_ops
    );

create index if not exists assets_company_maintenance_due_text_idx
    on assets(company_name, lower(coalesce(maintenance_due, '')), updated_at desc, id)
    where maintenance_due is not null and btrim(maintenance_due) <> '';

create index if not exists asset_maintenance_summary_company_due_plan_idx
    on asset_maintenance_summaries(company_name, maintenance_due, maintenance_overdue, next_service_due, asset_id);

create index if not exists asset_compliance_summary_company_due_plan_idx
    on asset_compliance_summaries(company_name, compliance_due, compliance_expired, compliance_status, asset_id);

create index if not exists asset_compliance_summary_company_expiration_plan_idx
    on asset_compliance_summaries(
        company_name,
        registration_expires_at,
        annual_inspection_expires_at,
        insurance_expires_at,
        asset_id
    );

create index if not exists asset_location_history_company_search_idx
    on asset_location_history using gin (
        company_name gin_trgm_ops,
        city gin_trgm_ops,
        state gin_trgm_ops,
        related_load_id gin_trgm_ops
    );

create index if not exists asset_location_history_company_latest_idx2
    on asset_location_history(company_name, asset_id, location_timestamp desc, id);

create index if not exists asset_assignments_company_target_search_idx
    on asset_assignments using gin (
        company_name gin_trgm_ops,
        load_id gin_trgm_ops,
        driver gin_trgm_ops,
        carrier gin_trgm_ops,
        terminal gin_trgm_ops,
        yard gin_trgm_ops
    )
    where status = 'active';

-- Expected query plans:
-- GET /api/assets and GET /api/assets/export should begin with a
-- company-scoped assets index, then apply the most selective unit number,
-- VIN/serial, plate, status, type, terminal, owner, updated, current-load,
-- maintenance-due, compliance-due, assignment, or location predicate before
-- residual filtering. Detail and inspector sections should hydrate child rows
-- through company-first indexes by asset_id.
--
-- Pagination performance:
-- directory and export pagination is expected to stay bounded by route limit
-- and cursor controls. Sort indexes include updated_at or id as deterministic
-- tie breakers so common list/export pages do not require full tenant scans.
-- Trigram search indexes are intended for narrowed operator searches, not
-- unbounded export scans.
--
-- Rollback: drop only the indexes in this migration if a query-plan regression
-- is detected. No data table or column is removed by this migration.
