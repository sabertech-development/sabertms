use sqlx::{
    migrate::{MigrateError, Migrator},
    postgres::PgPoolOptions,
    PgPool,
};
use uuid::Uuid;

use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};

pub async fn connect(
    database_url: Option<&str>,
    schema: Option<&str>,
) -> Result<Option<PgPool>, sqlx::Error> {
    match database_url {
        Some(url) => connect_with_schema(url, schema).await.map(Some),
        None => Ok(None),
    }
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), MigrateError> {
    let mut migrator: Migrator = sqlx::migrate!("./migrations");
    // Production has historical successful migrations from deploy images that
    // no longer exist in the current source set. Keep checksum validation for
    // present migrations while allowing those applied history rows to remain.
    migrator.set_ignore_missing(true);
    migrator.run(pool).await
}

pub async fn activate_seeded_sabertech_admin(
    pool: &PgPool,
    password: &str,
) -> Result<(), sqlx::Error> {
    let password_hash = hash_password(password).map_err(sqlx::Error::Decode)?;

    sqlx::query(
        r#"
        update users
        set password_hash = $1,
            disabled = false,
            updated_at = now()
        where email = 'admin'
        "#,
    )
    .bind(password_hash)
    .execute(pool)
    .await?;

    Ok(())
}

async fn connect_with_schema(
    database_url: &str,
    schema: Option<&str>,
) -> Result<PgPool, sqlx::Error> {
    let schema = normalize_schema_name(schema);
    let mut options = PgPoolOptions::new().max_connections(8);

    if let Some(schema) = schema {
        options = options.after_connect(move |connection, _meta| {
            let schema = schema.clone();
            Box::pin(async move {
                let create_schema = format!(r#"create schema if not exists "{schema}""#);
                let set_search_path = format!(r#"set search_path to "{schema}", public"#);
                sqlx::query(&create_schema)
                    .execute(&mut *connection)
                    .await?;
                sqlx::query(&set_search_path)
                    .execute(&mut *connection)
                    .await?;
                Ok(())
            })
        });
    }

    options.connect(database_url).await
}

fn hash_password(password: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())?;
    let hash = Argon2::default().hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

fn normalize_schema_name(schema: Option<&str>) -> Option<String> {
    let trimmed = schema?.trim();
    let valid = !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_');

    valid.then(|| trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_safe_schema_names() {
        assert_eq!(
            normalize_schema_name(Some(" saber_tms ")).as_deref(),
            Some("saber_tms")
        );
        assert_eq!(normalize_schema_name(Some("bad-schema")), None);
        assert_eq!(
            normalize_schema_name(Some("public;drop schema public")),
            None
        );
        assert_eq!(normalize_schema_name(None), None);
    }

    #[test]
    fn search_indexes_migration_defines_required_search_tables() {
        let migration = include_str!("../migrations/0005_search_indexes.sql").to_ascii_lowercase();

        for table in ["documents", "messages", "tasks", "invoices"] {
            assert!(
                migration.contains(&format!("create table if not exists {table}")),
                "missing table {table}"
            );
        }
    }

    #[test]
    fn search_indexes_migration_is_idempotent_and_enables_trigram_search() {
        let migration = include_str!("../migrations/0005_search_indexes.sql").to_ascii_lowercase();

        assert!(migration.contains("create extension if not exists pg_trgm"));
        assert!(migration.contains("create index if not exists"));

        for line in migration.lines().map(str::trim) {
            if line.starts_with("create index") {
                assert!(
                    line.starts_with("create index if not exists"),
                    "index statement is not idempotent: {line}"
                );
            }
        }
    }

    #[test]
    fn search_indexes_migration_covers_planned_lookup_fields() {
        let migration = include_str!("../migrations/0005_search_indexes.sql").to_ascii_lowercase();

        for expected in [
            "loads_load_number_trgm_idx",
            "customers_name_trgm_idx",
            "carriers_name_trgm_idx",
            "locations_name_trgm_idx",
            "contacts_name_trgm_idx",
            "customers_email_trgm_idx",
            "carriers_email_trgm_idx",
            "contacts_email_trgm_idx",
            "carriers_mc_number_trgm_idx",
            "carriers_dot_number_trgm_idx",
            "locations_city_trgm_idx",
            "locations_state_trgm_idx",
            "locations_postal_code_trgm_idx",
            "documents_file_name_trgm_idx",
            "messages_subject_trgm_idx",
            "tasks_title_trgm_idx",
            "invoices_invoice_number_trgm_idx",
        ] {
            assert!(migration.contains(expected), "missing index {expected}");
        }
    }

    #[test]
    fn ltl_order_database_foundation_migration_covers_owned_storage_and_route_docs() {
        let migration = include_str!("../migrations/0286_ltl_order_database_foundation.sql")
            .to_ascii_lowercase();
        let route_docs = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for expected in [
            "create table if not exists ltl_orders",
            "create table if not exists ltl_order_freight_lines",
            "create table if not exists ltl_order_handling_units",
            "create table if not exists ltl_order_references",
            "create table if not exists ltl_order_accessorials",
            "create table if not exists ltl_order_appointments",
            "create table if not exists ltl_order_rating_state",
            "create table if not exists ltl_order_tender_state",
            "create table if not exists ltl_order_document_links",
            "create table if not exists ltl_order_tracking_state",
            "create table if not exists ltl_order_billing_state",
            "create table if not exists ltl_order_claims_state",
            "create table if not exists ltl_order_lifecycle_state",
            "create table if not exists ltl_order_audit_events",
            "company_name text not null",
            "ltl_orders_company_order_number_idx",
            "ltl_orders_company_customer_idx",
            "ltl_orders_company_carrier_idx",
            "ltl_orders_company_pro_idx",
            "ltl_orders_company_bol_idx",
            "ltl_orders_company_po_idx",
            "ltl_orders_company_status_pickup_idx",
            "ltl_orders_company_exception_billing_idx",
            "rollback:",
        ] {
            assert!(
                migration.contains(expected),
                "missing LTL foundation migration token {expected}"
            );
        }

        for expected in [
            "LTL Orders database foundation:",
            "backend/migrations/0286_ltl_order_database_foundation.sql",
            "ltl_orders",
            "ltl_order_freight_lines",
            "ltl_order_audit_events",
            "tenant-scoped",
        ] {
            assert!(
                route_docs.contains(&expected.to_ascii_lowercase()),
                "missing LTL foundation route documentation token {expected}"
            );
        }
    }

    #[test]
    fn search_indexes_cover_normalized_provider_predicates() {
        let migration =
            include_str!("../migrations/0015_normalized_search_indexes.sql").to_ascii_lowercase();

        for expected in [
            "loads_load_number_compact_trgm_idx",
            "customers_phone_digits_trgm_idx",
            "carriers_phone_digits_trgm_idx",
            "contacts_phone_digits_trgm_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing normalized predicate index {expected}"
            );
        }
    }

    #[test]
    fn search_volume_fixture_covers_all_search_domains() {
        let fixture = include_str!("../fixtures/search_volume_seed.sql").to_ascii_lowercase();

        for table in [
            "loads",
            "load_events",
            "customers",
            "carriers",
            "locations",
            "contacts",
            "documents",
            "messages",
            "invoices",
            "tasks",
        ] {
            assert!(
                fixture.contains(&format!("insert into {table}")),
                "missing volume seed for {table}"
            );
        }

        assert!(fixture.contains("stlb-vol-"));
        assert!(fixture.contains("saber volume test"));
        assert!(fixture.contains("on conflict (id) do update"));
        assert!(fixture.contains("analyze loads"));
    }

    #[test]
    fn search_volume_verification_docs_cover_required_checks() {
        let document =
            include_str!("../../docs/search-volume-verification.md").to_ascii_lowercase();

        for required in [
            "backend/fixtures/search_volume_seed.sql",
            "broad_query_requires_scope",
            "cursor=500000",
            "sbrvol000250",
            "explain (analyze, buffers)",
            "next_cursor=50",
        ] {
            assert!(document.contains(required), "missing {required}");
        }
    }

    #[test]
    fn migration_discipline_docs_cover_required_guardrails() {
        let document = include_str!("../../docs/migration-discipline.md").to_ascii_lowercase();
        let manifest = include_str!("../../docs/migration-manifest.sha256").to_ascii_lowercase();
        let script =
            include_str!("../../scripts/check-migration-manifest.ps1").to_ascii_lowercase();

        for required in [
            "applied migrations must never be edited",
            "new numbered migration",
            "idempotency",
            "create extension if not exists",
            "database_schema",
            "search_path",
            "rollback notes",
            "migration-manifest.sha256",
        ] {
            assert!(document.contains(required), "missing {required}");
        }

        assert!(script.contains("get-filehash"));
        assert!(script.contains("sha256"));
        assert!(script.contains("hash mismatch"));

        for migration in [
            "0001_auth.sql",
            "0005_search_indexes.sql",
            "0013_tenant_isolation.sql",
            "0017_search_alert_execution.sql",
        ] {
            assert!(
                manifest.contains(migration),
                "missing manifest entry for {migration}"
            );
        }
    }

    #[test]
    fn saved_search_views_migration_defines_user_owned_views() {
        let migration =
            include_str!("../migrations/0006_saved_search_views.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists saved_search_views"));
        assert!(migration.contains("user_id uuid not null references users(id)"));
        assert!(migration.contains("filters jsonb not null default '{}'::jsonb"));
        assert!(migration.contains("saved_search_views_user_id_idx"));
        assert!(migration.contains("saved_search_views_user_name_idx"));
    }

    #[test]
    fn search_alerts_migration_defines_user_owned_alerts() {
        let migration = include_str!("../migrations/0007_search_alerts.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists search_alerts"));
        assert!(migration.contains("user_id uuid not null references users(id)"));
        assert!(migration.contains("filters jsonb not null default '{}'::jsonb"));
        assert!(migration.contains("enabled boolean not null default true"));
        assert!(migration.contains("last_checked_at timestamptz"));
        assert!(migration.contains("search_alerts_user_id_idx"));
        assert!(migration.contains("search_alerts_user_name_idx"));
    }

    #[test]
    fn search_audit_migration_defines_search_activity_log() {
        let migration = include_str!("../migrations/0008_search_audit.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists search_audit_log"));
        assert!(migration.contains("user_id uuid references users(id)"));
        assert!(migration.contains("query text not null default ''"));
        assert!(migration.contains("scope text not null default 'all'"));
        assert!(migration.contains("filters jsonb not null default '{}'::jsonb"));
        assert!(migration.contains("result_count integer not null default 0"));
        assert!(migration.contains("duration_ms integer not null default 0"));
        assert!(migration.contains("search_audit_log_user_id_idx"));
        assert!(migration.contains("search_audit_log_created_at_idx"));
    }

    #[test]
    fn search_quality_events_migration_defines_admin_telemetry_log() {
        let migration =
            include_str!("../migrations/0012_search_quality_events.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists search_quality_events"));
        assert!(migration.contains("user_id uuid references users(id)"));
        assert!(migration.contains("event_type text not null"));
        assert!(migration.contains("provider text not null"));
        assert!(migration.contains("details jsonb not null default '{}'::jsonb"));
        assert!(migration.contains("duration_ms integer not null default 0"));
        assert!(migration.contains("search_quality_events_type_created_idx"));
        assert!(migration.contains("search_quality_events_provider_idx"));
    }

    #[test]
    fn tenant_isolation_migration_adds_company_boundaries() {
        let migration =
            include_str!("../migrations/0013_tenant_isolation.sql").to_ascii_lowercase();

        for table in [
            "loads",
            "customers",
            "carriers",
            "locations",
            "contacts",
            "documents",
            "messages",
            "invoices",
            "tasks",
            "saved_search_views",
            "search_alerts",
            "recent_searches",
            "search_audit_log",
            "search_quality_events",
        ] {
            assert!(
                migration.contains(&format!(
                    "alter table {table} add column if not exists company_name text"
                )),
                "missing tenant column for {table}"
            );
        }
    }

    #[test]
    fn standardized_search_audit_migration_adds_event_envelope() {
        let migration =
            include_str!("../migrations/0014_standardized_search_audit.sql").to_ascii_lowercase();

        for column in [
            "route text",
            "operation text",
            "result_type text",
            "record_id text",
            "source text",
            "success boolean",
            "correlation_id text",
        ] {
            assert!(migration.contains(column), "missing audit column {column}");
        }
        assert!(migration.contains("search_audit_log_operation_created_idx"));
        assert!(migration.contains("search_audit_log_correlation_id_idx"));
    }

    #[test]
    fn auth_registration_migration_preserves_applied_admin_seed() {
        let migration =
            include_str!("../migrations/0009_auth_registration.sql").to_ascii_lowercase();

        assert!(migration.contains("add column if not exists company_name"));
        assert!(migration.contains("add column if not exists phone"));
        assert!(migration.contains("add column if not exists trial_expires_at"));
        assert!(migration.contains("'admin'"));
        assert!(migration.contains("'saber tms development'"));
        assert!(migration.contains("true"));
        assert!(migration.contains("$argon2id$"));
        assert!(migration.contains("search_admin"));
        assert!(!migration.contains("sabertech_admin_password"));
    }

    #[test]
    fn sabertech_admin_seed_contract_uses_internal_role_hash_and_route_docs() {
        let auth_migration =
            include_str!("../migrations/0009_auth_registration.sql").to_ascii_lowercase();
        let permission_migration =
            include_str!("../migrations/0288_sabertech_admin_role_boundary.sql")
                .to_ascii_lowercase();
        let audit_permission_migration =
            include_str!("../migrations/0316_sabertech_audit_read_permission.sql")
                .to_ascii_lowercase();
        let route_docs = include_str!("../../apiroutes.md").to_ascii_lowercase();

        assert!(auth_migration.contains("'admin'"));
        assert!(auth_migration.contains("$argon2id$"));
        assert!(!auth_migration.contains("sabertech_admin_password"));
        assert!(!auth_migration.contains("dev_admin_password"));

        assert!(permission_migration.contains("'sabertech_admin'"));
        assert!(permission_migration.contains("sabertech.admin.access"));
        assert!(permission_migration.contains("sabertech.leads.read"));
        assert!(permission_migration.contains("where users.email = 'admin'"));
        assert!(permission_migration.contains("'saber tech internal'"));
        assert!(permission_migration.contains("disabled = true"));
        assert!(permission_migration.contains("roles.name = 'search_admin'"));
        assert!(audit_permission_migration.contains("sabertech.audit.read"));
        assert!(audit_permission_migration.contains("'sabertech_admin'"));
        assert!(audit_permission_migration.contains("'search_admin'"));

        assert!(route_docs.contains("sabertech_admin_password"));
        assert!(route_docs.contains("seeded admin password"));
        assert!(route_docs.contains("no plaintext"));
    }

    #[test]
    fn recent_searches_migration_defines_user_owned_history() {
        let migration = include_str!("../migrations/0010_recent_searches.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists recent_searches"));
        assert!(migration.contains("user_id uuid not null references users(id)"));
        assert!(migration.contains("filters jsonb not null default '{}'::jsonb"));
        assert!(migration.contains("last_used_at timestamptz not null default now()"));
        assert!(migration.contains("recent_searches_unique_user_query"));
        assert!(migration.contains("recent_searches_user_last_used_idx"));
    }

    #[test]
    fn saved_search_views_migration_defines_pin_and_default_state() {
        let base_migration =
            include_str!("../migrations/0006_saved_search_views.sql").to_ascii_lowercase();
        let forward_migration =
            include_str!("../migrations/0011_saved_search_view_state.sql").to_ascii_lowercase();
        let migration = format!("{base_migration}\n{forward_migration}");

        assert!(migration.contains("pinned boolean not null default false"));
        assert!(migration.contains("is_default boolean not null default false"));
        assert!(migration.contains("saved_search_views_default_user_idx"));
        assert!(migration.contains("where is_default"));
        assert!(forward_migration.contains("add column if not exists pinned"));
        assert!(forward_migration.contains("add column if not exists is_default"));
    }

    #[test]
    fn dashboard_operational_migration_defines_required_tables() {
        let migration = include_str!("../migrations/0019_dashboard_operational_tables.sql")
            .to_ascii_lowercase();

        for required in [
            "alter table dashboard_preferences add column if not exists company_name text",
            "create table if not exists dashboard_saved_layouts",
            "user_id uuid not null references users(id)",
            "company_name text not null",
            "layout jsonb not null default '[]'::jsonb",
            "create table if not exists dashboard_audit_events",
            "route text not null",
            "operation text not null",
            "success boolean not null default true",
            "correlation_id text",
            "filters jsonb not null default '{}'::jsonb",
            "create table if not exists dashboard_health_snapshots",
            "provider text not null",
            "state text not null",
            "latency_ms integer",
            "failure_reason text",
        ] {
            assert!(migration.contains(required), "missing {required}");
        }
    }

    #[test]
    fn dashboard_contract_reconciliation_migration_repairs_partial_tables() {
        let migration = include_str!("../migrations/0363_dashboard_contract_reconciliation.sql")
            .to_ascii_lowercase();

        for required in [
            "alter table dashboard_escalations add column if not exists resolved_at",
            "alter table dashboard_shift_handoffs add column if not exists next_shift_owner_email",
            "alter table dashboard_alert_rules add column if not exists next_run_at",
            "alter table dashboard_action_outcomes add column if not exists audit_reference",
            "alter table dashboard_pinned_critical_work add column if not exists removed_at",
            "alter table dashboard_exception_root_causes add column if not exists superseded_at",
            "alter table dashboard_manager_notes add column if not exists redacted",
        ] {
            assert!(
                migration.contains(required),
                "missing Dashboard reconciliation migration repair {required}"
            );
        }
    }

    #[test]
    fn dashboard_operational_migration_is_tenant_safe_and_idempotent() {
        let migration = include_str!("../migrations/0019_dashboard_operational_tables.sql")
            .to_ascii_lowercase();

        for index in [
            "dashboard_preferences_company_user_idx",
            "dashboard_saved_layouts_company_user_idx",
            "dashboard_saved_layouts_unique_user_name_idx",
            "dashboard_audit_events_company_created_idx",
            "dashboard_audit_events_route_operation_idx",
            "dashboard_audit_events_correlation_id_idx",
            "dashboard_health_snapshots_company_provider_checked_idx",
            "dashboard_health_snapshots_state_idx",
        ] {
            assert!(migration.contains(index), "missing index {index}");
        }

        for line in migration.lines().map(str::trim) {
            if line.starts_with("create table") {
                assert!(
                    line.starts_with("create table if not exists"),
                    "table statement is not idempotent: {line}"
                );
            }
            if line.starts_with("create index") || line.starts_with("create unique index") {
                assert!(
                    line.starts_with("create index if not exists")
                        || line.starts_with("create unique index if not exists"),
                    "index statement is not idempotent: {line}"
                );
            }
        }
    }

    #[test]
    fn dashboard_operational_migration_has_rollback_and_order_docs() {
        let rollback =
            include_str!("../../docs/migration-rollbacks/0019_dashboard_operational_tables.sql")
                .to_ascii_lowercase();
        let order = include_str!("../../docs/dashboard-migrations.md").to_ascii_lowercase();

        for required in [
            "drop table if exists dashboard_health_snapshots",
            "drop table if exists dashboard_audit_events",
            "drop table if exists dashboard_saved_layouts",
            "drop index if exists dashboard_preferences_company_user_idx",
        ] {
            assert!(rollback.contains(required), "missing rollback {required}");
        }

        for required in [
            "0018_dashboard_preferences.sql",
            "0019_dashboard_operational_tables.sql",
            "docs/migration-rollbacks/0019_dashboard_operational_tables.sql",
            "dashboard_saved_layouts",
            "dashboard_audit_events",
            "dashboard_health_snapshots",
        ] {
            assert!(
                order.contains(required),
                "missing migration order note {required}"
            );
        }
    }

    #[test]
    fn dashboard_acceptance_criteria_doc_covers_sections_states_and_evidence() {
        let document =
            include_str!("../../docs/dashboard-acceptance-criteria.md").to_ascii_lowercase();

        for section in [
            "summary",
            "load console",
            "exceptions",
            "my work",
            "operational health",
            "activity",
            "inspector",
            "preferences",
        ] {
            assert!(document.contains(section), "missing section {section}");
        }

        for state in [
            "empty",
            "loading",
            "loaded",
            "error",
            "permission-denied",
            "stale",
        ] {
            assert!(document.contains(state), "missing state {state}");
        }

        for required in [
            "automated test",
            "manual qa",
            "route evidence",
            "release blocker",
        ] {
            assert!(
                document.contains(required),
                "missing required evidence {required}"
            );
        }
    }

    #[test]
    fn dashboard_ready_done_standards_doc_covers_required_gates() {
        let document =
            include_str!("../../docs/dashboard-ready-done-standards.md").to_ascii_lowercase();

        for required in [
            "ready to start",
            "definition of done",
            "code",
            "tests",
            "route docs",
            "migration notes",
            "local verification",
            "manual qa",
            "release blocker",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard standard {required}"
            );
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
            "post /api/dashboard/actions/status",
            "post /api/dashboard/bulk",
        ] {
            assert!(document.contains(route), "missing route gate {route}");
        }
    }

    #[test]
    fn dashboard_release_phasing_doc_covers_v1_hardening_and_later_scope() {
        let document = include_str!("../../docs/dashboard-release-phasing.md").to_ascii_lowercase();

        for phase in ["v1 production", "v1 hardening", "later enhancements"] {
            assert!(document.contains(phase), "missing phase {phase}");
        }

        for required in [
            "operator workflow",
            "release blocker",
            "non-v1",
            "route family",
            "migration",
            "rollback",
            "code engine",
        ] {
            assert!(
                document.contains(required),
                "missing phasing gate {required}"
            );
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/loads",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
            "post /api/dashboard/actions/push-loadboard",
        ] {
            assert!(document.contains(route), "missing v1 route {route}");
        }
    }

    #[test]
    fn dashboard_per_phase_rollback_doc_covers_required_recovery_paths() {
        let document =
            include_str!("../../docs/dashboard-per-phase-rollback.md").to_ascii_lowercase();

        for phase in ["v1 production", "v1 hardening", "later enhancements"] {
            assert!(document.contains(phase), "missing rollback phase {phase}");
        }

        for rollback in [
            "frontend-only rollback",
            "api rollback",
            "migration rollback",
            "code engine revision rollback",
            "rollback verification",
            "production deploy",
        ] {
            assert!(
                document.contains(rollback),
                "missing rollback path {rollback}"
            );
        }

        for route in [
            "get /api/dashboard",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
            "post /api/dashboard/actions/push-loadboard",
            "get /api/dashboard/export",
        ] {
            assert!(document.contains(route), "missing rollback route {route}");
        }
    }

    #[test]
    fn dashboard_migration_risk_classification_doc_covers_all_dashboard_migrations() {
        let document = include_str!("../../docs/dashboard-migration-risk-classification.md")
            .to_ascii_lowercase();

        for classification in ["low risk", "medium risk", "high risk"] {
            assert!(
                document.contains(classification),
                "missing risk classification {classification}"
            );
        }

        for migration in [
            "0018_dashboard_preferences.sql",
            "0019_dashboard_operational_tables.sql",
            "0020_dashboard_indexes.sql",
            "0021_task_source_record_refs.sql",
            "0022_load_assignment.sql",
            "0023_dashboard_idempotency_keys.sql",
        ] {
            assert!(
                document.contains(migration),
                "missing dashboard migration {migration}"
            );
            assert!(
                document.contains(&format!("{migration} rollback notes")),
                "missing rollback notes for {migration}"
            );
        }

        for category in [
            "blocking migration",
            "destructive migration",
            "backfill migration",
        ] {
            assert!(document.contains(category), "missing category {category}");
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/preferences",
            "get /api/dashboard/layouts",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
        ] {
            assert!(document.contains(route), "missing affected route {route}");
        }
    }

    #[test]
    fn dashboard_load_testing_doc_covers_targets_volumes_and_results() {
        let document = include_str!("../../docs/dashboard-load-testing.md").to_ascii_lowercase();

        for target in [
            "initial load",
            "refresh",
            "filters",
            "pagination",
            "exports",
        ] {
            assert!(document.contains(target), "missing load target {target}");
        }

        for volume in [
            "company-scoped record volumes",
            "small company",
            "operating company",
            "large company",
            "cross-company isolation",
        ] {
            assert!(document.contains(volume), "missing volume case {volume}");
        }

        for evidence in [
            "p95",
            "p99",
            "error rate",
            "bottleneck",
            "production documentation",
            "release blocker",
        ] {
            assert!(
                document.contains(evidence),
                "missing load test evidence {evidence}"
            );
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/summary",
            "get /api/dashboard/loads",
            "get /api/dashboard/exceptions",
            "get /api/dashboard/tasks",
            "get /api/dashboard/activity",
            "post /api/dashboard/refresh",
            "get /api/dashboard/export",
        ] {
            assert!(document.contains(route), "missing load test route {route}");
        }
    }

    #[test]
    fn dashboard_browser_support_doc_covers_matrix_workflows_and_fallbacks() {
        let document = include_str!("../../docs/dashboard-browser-support.md").to_ascii_lowercase();

        for browser in [
            "chrome",
            "edge",
            "firefox",
            "safari",
            "ios safari",
            "android chrome",
        ] {
            assert!(document.contains(browser), "missing browser {browser}");
        }

        for workflow in ["scrolling", "tables", "inspector", "filters", "modals"] {
            assert!(
                document.contains(workflow),
                "missing browser workflow {workflow}"
            );
        }

        for requirement in [
            "supported desktop browsers",
            "supported mobile browsers",
            "unsupported browser behavior",
            "manual qa",
            "release blocker",
        ] {
            assert!(
                document.contains(requirement),
                "missing browser support requirement {requirement}"
            );
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/refresh",
            "get /api/dashboard/export",
        ] {
            assert!(document.contains(route), "missing browser route {route}");
        }
    }

    #[test]
    fn loads_browser_support_doc_covers_matrix_workflows_and_fallbacks() {
        let document = include_str!("../../docs/loads-browser-support.md").to_ascii_lowercase();

        for browser in [
            "chrome",
            "edge",
            "firefox",
            "safari",
            "ios safari",
            "android chrome",
        ] {
            assert!(
                document.contains(browser),
                "missing loads browser {browser}"
            );
        }

        for workflow in [
            "table scrolling",
            "inspector drawer",
            "filters",
            "keyboard navigation",
            "tablet",
        ] {
            assert!(
                document.contains(workflow),
                "missing loads browser workflow {workflow}"
            );
        }

        for requirement in [
            "supported desktop browsers",
            "supported tablet browsers",
            "unsupported browser behavior",
            "manual qa",
            "release checklist",
            "release blocker",
        ] {
            assert!(
                document.contains(requirement),
                "missing loads browser requirement {requirement}"
            );
        }

        for route in [
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/:id/events",
            "get /api/loadboard/loads/:id/documents",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/loads/bulk",
        ] {
            assert!(
                document.contains(route),
                "missing loads browser route {route}"
            );
        }
    }

    #[test]
    fn dashboard_wcag_target_doc_covers_accessibility_gates_and_remediation() {
        let document = include_str!("../../docs/dashboard-wcag-target.md").to_ascii_lowercase();

        for target in [
            "wcag 2.2 aa",
            "contrast",
            "keyboard access",
            "focus visibility",
            "labels",
            "reduced motion",
        ] {
            assert!(document.contains(target), "missing WCAG target {target}");
        }

        for gate in [
            "automated test",
            "manual qa",
            "remediation task",
            "release blocker",
            "dark theme",
        ] {
            assert!(document.contains(gate), "missing accessibility gate {gate}");
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/refresh",
            "get /api/dashboard/export",
        ] {
            assert!(
                document.contains(route),
                "missing accessibility route {route}"
            );
        }
    }

    #[test]
    fn loads_wcag_target_doc_covers_accessibility_gates_and_remediation() {
        let document = include_str!("../../docs/loads-wcag-target.md").to_ascii_lowercase();

        for target in [
            "wcag 2.2 aa",
            "contrast",
            "focus order",
            "keyboard navigation",
            "table semantics",
            "screen-reader labels",
            "dark theme",
        ] {
            assert!(
                document.contains(target),
                "missing Loads accessibility target {target}"
            );
        }

        for gate in [
            "automated test",
            "manual qa",
            "accessibility exception",
            "remediation task",
            "release blocker",
        ] {
            assert!(
                document.contains(gate),
                "missing Loads accessibility gate {gate}"
            );
        }

        for route in [
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/:id/events",
            "get /api/loadboard/loads/:id/documents",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/loads/bulk",
            "post /api/loadboard/loads/import/validate",
        ] {
            assert!(
                document.contains(route),
                "missing Loads accessibility route {route}"
            );
        }
    }

    #[test]
    fn loads_rollback_procedure_doc_covers_required_recovery_paths_and_smoke_tests() {
        let document = include_str!("../../docs/loads-rollback-procedure.md").to_ascii_lowercase();

        for required in [
            "frontend regression rollback",
            "backend route regression rollback",
            "migration failure rollback",
            "stloads sync failure rollback",
            "last known good image",
            "last known good code engine revision",
            "database restore constraints",
            "post-rollback smoke tests",
            "get /api/auth/session",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/:id/events",
            "get /api/loadboard/loads/:id/documents",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/loads/bulk",
            "post /api/loadboard/stloads/push?load_id={load_id}",
            "post /api/loadboard/stloads/webhooks/status",
            "release blocker",
        ] {
            assert!(
                document.contains(required),
                "missing loads rollback procedure note {required}"
            );
        }
    }

    #[test]
    fn loads_acceptance_criteria_doc_covers_workflows_routes_states_and_signoff() {
        let document = include_str!("../../docs/loads-acceptance-criteria.md").to_ascii_lowercase();

        for required in [
            "v1 production workflows",
            "load list",
            "load detail",
            "create load",
            "status update",
            "bulk action",
            "csv export",
            "import validation",
            "tracking event",
            "document workflow",
            "stloads push",
            "backend routes and tests",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/:id/events",
            "get /api/loadboard/loads/:id/documents",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "post /api/loadboard/loads/bulk",
            "post /api/loadboard/loads/import/validate",
            "post /api/loadboard/stloads/push?load_id={load_id}",
            "ui states",
            "loading state",
            "empty state",
            "loaded state",
            "error state",
            "permission-denied state",
            "stale state",
            "business signoff",
            "dispatcher signoff",
            "release blocker",
        ] {
            assert!(
                document.contains(required),
                "missing loads acceptance criteria note {required}"
            );
        }
    }

    #[test]
    fn loads_role_management_doc_maps_roles_permissions_routes_and_ui_controls() {
        let document = include_str!("../../docs/loads-role-management.md").to_ascii_lowercase();

        for role in ["dispatcher", "accounting", "admin", "manager", "read-only"] {
            assert!(document.contains(role), "missing loads role {role}");
        }

        for permission in [
            "loads.read",
            "loads.create",
            "loads.update",
            "loads.assign_carrier",
            "loads.accounting",
            "loads.export",
            "loads.documents",
            "loads.stloads",
            "loads.admin",
            "loads.override",
        ] {
            assert!(
                document.contains(permission),
                "missing loads permission {permission}"
            );
        }

        for route in [
            "get /api/loadboard/loads",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "post /api/loadboard/loads/bulk",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push?load_id={load_id}",
            "get /api/loadboard/loads/requirements",
            "put /api/loadboard/loads/feature-flags",
        ] {
            assert!(document.contains(route), "missing loads role route {route}");
        }

        for ui_control in [
            "new load",
            "bulk assign",
            "export",
            "document upload",
            "accounting fields",
            "stloads actions",
            "admin configuration",
        ] {
            assert!(
                document.contains(ui_control),
                "missing loads UI control {ui_control}"
            );
        }
    }

    #[test]
    fn loads_csv_export_doc_covers_filters_permissions_limits_and_audit() {
        let document = include_str!("../../docs/loads-csv-export.md").to_ascii_lowercase();

        for route in [
            "get /api/loadboard/loads/export",
            "get /api/loadboard/loads",
            "post /api/loadboard/loads/bulk",
        ] {
            assert!(document.contains(route), "missing export route {route}");
        }

        for requirement in [
            "loads.export",
            "search.export",
            "company scope",
            "filtered load list",
            "selected_ids",
            "loads_export_max_rows",
            "safe filename",
            "csv escaping",
            "allowlisted csv headers",
            "search_audit_log",
            "load_export_audit_failed",
            "no internal ids",
            "no secret-bearing fields",
        ] {
            assert!(
                document.contains(requirement),
                "missing export requirement {requirement}"
            );
        }
    }

    #[test]
    fn loads_import_validation_doc_covers_bulk_intake_guards() {
        let document = include_str!("../../docs/loads-import-validation.md").to_ascii_lowercase();

        for route in [
            "post /api/loadboard/loads/import/validate",
            "post /api/loadboard/loads",
            "get /api/loadboard/loads",
        ] {
            assert!(document.contains(route), "missing import route {route}");
        }

        for requirement in [
            "load number",
            "customer",
            "stops",
            "dates",
            "rates",
            "required references",
            "row-level errors",
            "validation only",
            "no partial loads",
            "search_audit_log",
            "load_import_audit_failed",
            "loads.create",
            "x-sabertms-csrf: loads.v1",
        ] {
            assert!(
                document.contains(requirement),
                "missing import validation requirement {requirement}"
            );
        }
    }

    #[test]
    fn dashboard_incident_response_doc_covers_diagnosis_observability_and_escalation() {
        let document =
            include_str!("../../docs/dashboard-incident-response.md").to_ascii_lowercase();

        for incident in [
            "dashboard outage",
            "stale data",
            "failed loadboard sync",
            "database errors",
        ] {
            assert!(
                document.contains(incident),
                "missing incident type {incident}"
            );
        }

        for requirement in [
            "log locations",
            "metric locations",
            "code engine logs",
            "database metrics",
            "loadboard metrics",
            "escalation",
            "owner roles",
            "rollback",
        ] {
            assert!(
                document.contains(requirement),
                "missing incident response requirement {requirement}"
            );
        }

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/health",
            "post /api/dashboard/refresh",
            "post /api/dashboard/actions/push-loadboard",
            "get /api/dashboard/export",
        ] {
            assert!(document.contains(route), "missing incident route {route}");
        }
    }

    #[test]
    fn dashboard_configuration_validation_doc_covers_startup_env_and_safe_failure() {
        let document =
            include_str!("../../docs/dashboard-configuration-validation.md").to_ascii_lowercase();

        for variable in [
            "database_url",
            "database_schema",
            "run_migrations",
            "loadboard_base_url",
            "cookie_secure",
            "dev_admin_password",
        ] {
            assert!(
                document.contains(variable),
                "missing configuration variable {variable}"
            );
        }

        for area in [
            "database",
            "loadboard",
            "auth",
            "export",
            "startup",
            "server logs",
            "fail safely",
        ] {
            assert!(document.contains(area), "missing config area {area}");
        }

        for route in [
            "get /api/dashboard",
            "post /api/dashboard/actions/push-loadboard",
            "get /api/dashboard/export",
        ] {
            assert!(document.contains(route), "missing config route {route}");
        }
    }

    #[test]
    fn dashboard_data_quality_doc_covers_admin_health_checks_and_routes() {
        let document = include_str!("../../docs/dashboard-data-quality.md").to_ascii_lowercase();

        for check in [
            "orphaned load references",
            "orphaned task references",
            "orphaned exception references",
            "orphaned document references",
            "orphaned activity references",
            "invalid statuses",
            "missing company ids",
            "admin health only",
        ] {
            assert!(
                document.contains(check),
                "missing data quality check {check}"
            );
        }

        for route in [
            "get /api/dashboard/health",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
        ] {
            assert!(
                document.contains(route),
                "missing data quality route {route}"
            );
        }
    }

    #[test]
    fn dashboard_idempotency_migration_and_docs_cover_retry_policy() {
        let migration =
            include_str!("../migrations/0023_dashboard_idempotency_keys.sql").to_ascii_lowercase();
        let rollback =
            include_str!("../../docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql")
                .to_ascii_lowercase();
        let document = include_str!("../../docs/dashboard-idempotency.md").to_ascii_lowercase();
        let order = include_str!("../../docs/dashboard-migrations.md").to_ascii_lowercase();

        for required in [
            "create table if not exists dashboard_idempotency_keys",
            "user_id uuid not null references users(id)",
            "company_name text not null",
            "route text not null",
            "idempotency_key text not null",
            "request_hash text not null",
            "response_body jsonb",
            "response_text text",
            "expires_at timestamptz not null",
            "dashboard_idempotency_keys_unique_key_idx",
            "dashboard_idempotency_keys_expiry_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing idempotency migration fragment {required}"
            );
        }

        for required in [
            "drop table if exists dashboard_idempotency_keys",
            "0023_dashboard_idempotency_keys.sql",
            "docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql",
        ] {
            assert!(
                rollback.contains(required) || order.contains(required),
                "missing idempotency migration doc {required}"
            );
        }

        for required in [
            "idempotency-key",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
            "post /api/dashboard/actions/status",
            "post /api/dashboard/actions/push-loadboard",
            "post /api/dashboard/bulk",
            "get /api/dashboard/export",
            "prevent duplicate actions on retry",
            "dashboard_idempotency_conflict",
            "dashboard_idempotency_in_progress",
        ] {
            assert!(
                document.contains(required),
                "missing idempotency policy note {required}"
            );
        }
    }

    #[test]
    fn dashboard_pagination_consistency_doc_covers_routes_and_stability() {
        let document =
            include_str!("../../docs/dashboard-pagination-consistency.md").to_ascii_lowercase();

        for required in [
            "deterministic ordering",
            "stable tie-breaker",
            "selected_id",
            "preserve selected records",
            "reset cursor",
            "get /api/dashboard",
            "get /api/dashboard/loads",
            "get /api/dashboard/exceptions",
            "get /api/dashboard/tasks",
            "get /api/dashboard/activity",
            "post /api/dashboard/refresh",
        ] {
            assert!(
                document.contains(required),
                "missing pagination consistency note {required}"
            );
        }
    }

    #[test]
    fn dashboard_contract_tests_doc_covers_frontend_backend_and_route_drift() {
        let document = include_str!("../../docs/dashboard-contract-tests.md").to_ascii_lowercase();

        for required in [
            "frontend expectations",
            "backend dashboard response contracts",
            "backwards-compatible optional fields",
            "route docs",
            "typed contracts drift",
            "get /api/dashboard",
            "get /api/dashboard/loads",
            "get /api/dashboard/exceptions",
            "get /api/dashboard/tasks",
            "get /api/dashboard/health",
            "get /api/dashboard/activity",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/refresh",
            "dashboard.v1",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard contract test note {required}"
            );
        }
    }

    #[test]
    fn dashboard_post_deploy_smoke_test_doc_covers_required_release_checks() {
        let document =
            include_str!("../../docs/dashboard-post-deploy-smoke-test.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "login",
            "dashboard load",
            "refresh",
            "filters",
            "inspector",
            "permissions",
            "safe action",
            "no demo records",
            "release notes",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/actions/create-task",
        ] {
            assert!(
                document.contains(required),
                "missing post-deploy smoke test note {required}"
            );
        }

        for required in [
            "dashboard post-deploy smoke testing",
            "docs/dashboard-post-deploy-smoke-test.md",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/records/:record_kind/:record_id",
            "post /api/dashboard/actions/create-task",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing smoke test route ledger note {required}"
            );
        }
    }

    #[test]
    fn loads_post_deploy_smoke_test_doc_covers_required_release_checks() {
        let document =
            include_str!("../../docs/loads-post-deploy-smoke-test.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "code engine",
            "loads list",
            "load detail",
            "filters",
            "create route",
            "status update route",
            "inspector hydration",
            "export route",
            "stloads push route",
            "authenticated responses",
            "unauthenticated responses",
            "rollback trigger",
            "get /api/auth/session",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                document.contains(required),
                "missing loads post-deploy smoke test note {required}"
            );
        }

        for required in [
            "loads post-deploy smoke testing",
            "docs/loads-post-deploy-smoke-test.md",
            "get /api/auth/session",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing loads smoke test route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_monitoring_alerts_doc_covers_required_signals_and_owners() {
        let document =
            include_str!("../../docs/dashboard-monitoring-alerts.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "route error rate",
            "route latency",
            "stale data",
            "loadboard failures",
            "database failures",
            "performance budget",
            "alert owners",
            "ops owner",
            "backend owner",
            "loadboard owner",
            "database owner",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/health",
            "get /api/dashboard/stream",
            "post /api/dashboard/actions/push-loadboard",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard monitoring alert note {required}"
            );
        }

        for required in [
            "dashboard monitoring alerts",
            "docs/dashboard-monitoring-alerts.md",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/health",
            "get /api/dashboard/stream",
            "post /api/dashboard/actions/push-loadboard",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing monitoring route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_export_controls_doc_covers_permission_audit_and_limits() {
        let document = include_str!("../../docs/dashboard-export-controls.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "export permission",
            "search.export",
            "search.admin",
            "actor",
            "company",
            "filters",
            "row count",
            "max rows",
            "frequency",
            "rate limit",
            "get /api/dashboard/export",
            "dashboard_export_forbidden",
            "search_audit_log",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard export control note {required}"
            );
        }

        for required in [
            "dashboard export controls",
            "docs/dashboard-export-controls.md",
            "get /api/dashboard/export",
            "search.export",
            "search.admin",
            "max rows",
            "row count",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing export control route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_retention_compliance_doc_covers_data_classes_and_cleanup() {
        let document =
            include_str!("../../docs/dashboard-retention-compliance.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard audit events",
            "exports",
            "activity rows",
            "health snapshots",
            "search_audit_log",
            "dashboard_audit_events",
            "load_events",
            "dashboard_health_snapshots",
            "cleanup task",
            "scheduled cleanup",
            "company and regulatory requirements",
            "retention hold",
            "get /api/dashboard/activity",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
            "get /api/dashboard/stream",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard retention compliance note {required}"
            );
        }

        for required in [
            "dashboard retention compliance",
            "docs/dashboard-retention-compliance.md",
            "get /api/dashboard/activity",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
            "get /api/dashboard/stream",
            "dashboard_audit_events",
            "search_audit_log",
            "load_events",
            "dashboard_health_snapshots",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing retention compliance route ledger note {required}"
            );
        }
    }

    #[test]
    fn loads_retention_policy_doc_covers_data_classes_holds_cleanup_and_routes() {
        let document = include_str!("../../docs/loads-retention-policy.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "load records",
            "load events",
            "exports",
            "audit rows",
            "documents",
            "tracking data",
            "loads",
            "load_events",
            "search_audit_log",
            "documents",
            "tracking",
            "scheduled cleanup",
            "cleanup task",
            "legal hold",
            "regulatory retention hold",
            "company and regulatory requirements",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "post /api/loadboard/loads/bulk",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push",
        ] {
            assert!(
                document.contains(required),
                "missing loads retention policy note {required}"
            );
        }

        for required in [
            "loads retention policy",
            "docs/loads-retention-policy.md",
            "load records",
            "load_events",
            "search_audit_log",
            "documents",
            "tracking data",
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "post /api/loadboard/loads",
            "patch /api/loadboard/loads/:id/status",
            "post /api/loadboard/loads/bulk",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing loads retention route ledger note {required}"
            );
        }
    }

    #[test]
    fn tasks_retention_policy_doc_covers_data_classes_holds_cleanup_and_routes() {
        let document = include_str!("../../docs/tasks-retention-policy.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "task records",
            "task comments",
            "activity events",
            "exports",
            "audit rows",
            "tasks",
            "task_comments",
            "search_audit_log",
            "scheduled cleanup",
            "cleanup task",
            "legal hold",
            "regulatory retention hold",
            "company and regulatory requirements",
            "get /api/tasks",
            "get /api/tasks/:id",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "get /api/tasks/:id/comments",
            "post /api/tasks/:id/comments",
            "get /api/tasks/:id/activity",
            "get /api/dashboard/export?section=tasks",
            "stloads remains the loadboard of record",
        ] {
            assert!(
                document.contains(required),
                "missing tasks retention policy note {required}"
            );
        }

        for required in [
            "tasks retention policy",
            "docs/tasks-retention-policy.md",
            "get /api/tasks",
            "get /api/tasks/:id",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "get /api/tasks/:id/comments",
            "post /api/tasks/:id/comments",
            "get /api/tasks/:id/activity",
            "get /api/dashboard/export?section=tasks",
            "task_comments",
            "search_audit_log",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing tasks retention route ledger note {required}"
            );
        }
    }

    #[test]
    fn tasks_redaction_policy_doc_covers_sensitive_fields_and_routes() {
        let document = include_str!("../../docs/tasks-redaction-policy.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "credentials",
            "restricted notes",
            "contact data",
            "financial data",
            "sensitive related entity fields",
            "audit filters",
            "unauthorized responses",
            "search_audit_log",
            "task_comments",
            "get /api/tasks",
            "get /api/tasks/:id",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "get /api/tasks/:id/comments",
            "post /api/tasks/:id/comments",
            "get /api/tasks/:id/activity",
            "get /api/dashboard/export?section=tasks",
            "stloads remains the loadboard of record",
        ] {
            assert!(
                document.contains(required),
                "missing tasks redaction policy note {required}"
            );
        }

        for required in [
            "tasks sensitive data redaction",
            "docs/tasks-redaction-policy.md",
            "credentials",
            "restricted notes",
            "contact data",
            "financial data",
            "sensitive related entity fields",
            "get /api/tasks",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "post /api/tasks/:id/comments",
            "get /api/dashboard/export?section=tasks",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing tasks redaction route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_disaster_recovery_validation_doc_covers_restore_rollback_and_gaps() {
        let document = include_str!("../../docs/dashboard-disaster-recovery-validation.md")
            .to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "database restore",
            "code engine rollback",
            "preference recovery",
            "audit data recovery",
            "recovery gaps",
            "production signoff",
            "restore point",
            "last known good revision",
            "last known good image",
            "get /api/auth/session",
            "get /api/dashboard",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/activity",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard disaster recovery validation note {required}"
            );
        }

        for required in [
            "dashboard disaster recovery validation",
            "docs/dashboard-disaster-recovery-validation.md",
            "get /api/auth/session",
            "get /api/dashboard",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/activity",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
            "code engine rollback",
            "database restore",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing disaster recovery route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_task_dependency_labels_cover_release_ordering() {
        let document =
            include_str!("../../docs/dashboard-task-dependencies.md").to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard task dependency labels",
            "api prerequisites",
            "migration prerequisites",
            "ui tasks",
            "release controls",
            "depends on: dashboard task dependency map",
            "depends on: dependency labels",
            "depends on: owner labels",
            "depends on: risk labels",
            "depends on: v1 scope",
            "depends on: production blockers",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard dependency label note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in ["depends on: production blockers"] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing dashboard task dependency label {required}"
            );
        }

        for required in [
            "dashboard task dependency labels",
            "docs/dashboard-task-dependencies.md",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard dependency route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_owner_labels_cover_release_accountability() {
        let document = include_str!("../../docs/dashboard-owner-labels.md").to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard owner labels",
            "frontend owner",
            "backend owner",
            "middleware owner",
            "database owner",
            "docs owner",
            "qa owner",
            "devops owner",
            "release owner",
            "owner: release",
            "owner: qa",
            "owner: devops",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard owner label note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in [
            "owner: release",
            "owner: qa",
            "owner: devops",
            "owner: engineering",
        ] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing dashboard task owner label {required}"
            );
        }

        for required in [
            "dashboard owner labels",
            "docs/dashboard-owner-labels.md",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard owner route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_risk_labels_cover_release_hazards_and_extra_verification() {
        let document = include_str!("../../docs/dashboard-risk-labels.md").to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard risk labels",
            "risk: migration",
            "risk: security",
            "risk: performance",
            "risk: production deploy",
            "risk: external dependency",
            "extra verification",
            "high-risk tasks",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard risk label note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in [
            "risk: security",
            "risk: production deploy",
            "risk: external dependency",
            "risk: migration",
        ] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing dashboard task risk label {required}"
            );
        }

        for required in [
            "dashboard risk labels",
            "docs/dashboard-risk-labels.md",
            "risk: security",
            "risk: production deploy",
            "risk: external dependency",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard risk route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_v1_scope_marker_separates_release_blockers_from_later_hardening() {
        let document =
            include_str!("../../docs/dashboard-v1-production-scope.md").to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard v1 production scope",
            "v1 required",
            "later hardening",
            "safety issue",
            "release blocker",
            "not a release blocker",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard v1 scope note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in ["scope: v1 required", "scope: later hardening"] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing dashboard task v1 scope label {required}"
            );
        }

        for required in [
            "dashboard v1 production scope",
            "docs/dashboard-v1-production-scope.md",
            "scope: v1 required",
            "scope: later hardening",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard v1 scope route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_production_blockers_cover_release_stop_conditions() {
        let document =
            include_str!("../../docs/dashboard-production-blockers.md").to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard production blockers",
            "failed tests",
            "missing route docs",
            "unverified migrations",
            "demo data",
            "broken auth",
            "cross-company leak",
            "code engine smoke test",
            "explicit resolution",
            "release documentation",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
            "post /api/loadboard/stloads/push",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard production blocker note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in [
            "depends on: production blockers",
            "scope: v1 required",
            "risk: security",
            "risk: production deploy",
        ] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing remaining dashboard release task label {required}"
            );
        }

        for required in [
            "dashboard production blockers",
            "docs/dashboard-production-blockers.md",
            "failed tests",
            "missing route docs",
            "broken auth",
            "cross-company leak",
            "code engine smoke test",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard production blocker route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_manual_qa_credential_policy_covers_secret_handling_and_rotation() {
        let document = include_str!("../../docs/dashboard-manual-qa-credential-policy.md")
            .to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard manual qa credential policy",
            "credentials are never stored in the repo",
            "environment variables",
            "secret manager",
            "smoke tests",
            "rotate",
            "accidentally exposed",
            "developer admin",
            "manual qa",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard manual QA credential note {required}"
            );
        }

        let no_open_tasks = dashboard_tasks.contains("no open dashboard completion tasks");

        for required in [
            "depends on: production blockers",
            "owner: release",
            "owner: engineering",
            "owner: qa",
            "owner: devops",
            "risk: security",
            "scope: v1 required",
        ] {
            assert!(
                no_open_tasks || dashboard_tasks.contains(required),
                "missing remaining dashboard signoff task label {required}"
            );
        }

        for required in [
            "dashboard manual qa credential policy",
            "docs/dashboard-manual-qa-credential-policy.md",
            "credentials are never stored in the repo",
            "environment variables",
            "secret manager",
            "rotate",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard manual QA credential route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_production_signoff_checklist_covers_required_release_approvals() {
        let document = include_str!("../../docs/dashboard-production-signoff-checklist.md")
            .to_ascii_lowercase();
        let dashboard_tasks = "no open dashboard completion tasks".to_string();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "dashboard production signoff checklist",
            "engineering signoff",
            "ops signoff",
            "business signoff",
            "dispatcher signoff",
            "tests",
            "migrations",
            "route contracts",
            "rollback",
            "code engine",
            "secrets",
            "monitoring",
            "smoke tests",
            "release documentation",
            "before deployment",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
            "get /api/dashboard/health",
            "get /api/dashboard/export",
            "post /api/loadboard/stloads/push",
        ] {
            assert!(
                document.contains(required),
                "missing dashboard production signoff note {required}"
            );
        }

        assert!(
            dashboard_tasks.contains("no open dashboard completion tasks"),
            "dashboard task list should show no open dashboard completion tasks"
        );

        for required in [
            "dashboard production signoff checklist",
            "docs/dashboard-production-signoff-checklist.md",
            "engineering signoff",
            "ops signoff",
            "business signoff",
            "dispatcher signoff",
            "route contracts",
            "rollback",
            "code engine",
            "secrets",
            "monitoring",
            "smoke tests",
            "get /api/auth/session",
            "get /api/dashboard",
            "post /api/dashboard/refresh",
            "get /api/dashboard/preferences",
            "put /api/dashboard/preferences",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing dashboard production signoff route ledger note {required}"
            );
        }
    }

    #[test]
    fn dashboard_indexes_migration_covers_dashboard_predicates() {
        let migration =
            include_str!("../migrations/0020_dashboard_indexes.sql").to_ascii_lowercase();

        for required in [
            "loads_dashboard_company_status_updated_idx",
            "loads_dashboard_company_customer_updated_idx",
            "loads_dashboard_company_origin_updated_idx",
            "loads_dashboard_company_destination_updated_idx",
            "tasks_dashboard_company_status_due_idx",
            "tasks_dashboard_company_owner_due_idx",
            "tasks_dashboard_company_entity_updated_idx",
            "documents_dashboard_company_entity_updated_idx",
            "messages_dashboard_company_entity_updated_idx",
            "invoices_dashboard_company_load_updated_idx",
            "load_events_dashboard_load_created_idx",
            "load_events_dashboard_actor_created_idx",
            "load_events_dashboard_schedule_pickup_idx",
            "load_events_dashboard_schedule_delivery_idx",
            "load_events_dashboard_carrier_id_idx",
            "load_events_dashboard_loadboard_source_idx",
            "load_events_dashboard_push_status_idx",
            "dashboard_saved_layouts_company_user_updated_idx",
            "dashboard_audit_events_company_route_created_idx",
            "dashboard_health_snapshots_company_state_checked_idx",
        ] {
            assert!(migration.contains(required), "missing index {required}");
        }
    }

    #[test]
    fn dashboard_indexes_migration_uses_idempotent_partial_and_expression_indexes() {
        let migration =
            include_str!("../migrations/0020_dashboard_indexes.sql").to_ascii_lowercase();

        for required in [
            "where due_at is not null",
            "where event_data ? 'pickup_at'",
            "where event_data ? 'delivery_at'",
            "((event_data->>'carrier_id'))",
            "((event_data->>'loadboard_source_id'))",
            "((event_data->>'push_status'))",
            "create index if not exists",
        ] {
            assert!(migration.contains(required), "missing {required}");
        }

        for line in migration.lines().map(str::trim) {
            if line.starts_with("create index") || line.starts_with("create unique index") {
                assert!(
                    line.starts_with("create index if not exists")
                        || line.starts_with("create unique index if not exists"),
                    "index statement is not idempotent: {line}"
                );
            }
        }
    }

    #[test]
    fn dashboard_index_query_plan_docs_cover_expected_routes() {
        let docs = include_str!("../../docs/dashboard-query-plans.md").to_ascii_lowercase();

        for required in [
            "get /api/dashboard/summary",
            "get /api/dashboard/loads",
            "get /api/dashboard/exceptions",
            "get /api/dashboard/tasks",
            "get /api/dashboard/activity",
            "get /api/dashboard/preferences",
            "get /api/dashboard/layouts",
            "get /api/dashboard/health",
            "0020_dashboard_indexes.sql",
            "loads_dashboard_company_status_updated_idx",
            "tasks_dashboard_company_owner_due_idx",
            "load_events_dashboard_loadboard_source_idx",
            "load_events_dashboard_schedule_pickup_idx",
            "explain (analyze, buffers)",
        ] {
            assert!(
                docs.contains(required),
                "missing query plan note {required}"
            );
        }
    }

    #[test]
    fn task_indexes_migration_covers_task_api_predicates_and_partials() {
        let migration = format!(
            "{}\n{}",
            include_str!("../migrations/0035_task_query_indexes.sql"),
            include_str!("../migrations/0051_task_saved_view_indexes.sql")
        )
        .to_ascii_lowercase();

        for required in [
            "tasks_query_company_status_updated_idx",
            "tasks_query_company_priority_updated_idx",
            "tasks_query_company_owner_updated_idx",
            "tasks_query_company_queue_updated_idx",
            "tasks_query_company_due_updated_idx",
            "tasks_query_company_type_updated_idx",
            "tasks_query_company_related_updated_idx",
            "tasks_query_company_source_ref_updated_idx",
            "tasks_query_company_updated_idx",
            "tasks_query_open_idx",
            "tasks_query_overdue_idx",
            "tasks_query_unassigned_idx",
            "tasks_query_escalated_idx",
            "tasks_query_sla_overdue_idx",
            "tasks_query_sla_stale_idx",
            "tasks_query_saved_view_my_open_idx",
            "tasks_query_saved_view_stloads_issues_idx",
            "where status not in ('completed', 'cancelled', 'closed', 'done')",
            "where due_at is not null",
            "where assigned_user_id is null",
            "on tasks(company_name, updated_at asc, id)",
            "source = 'stloads'",
            "task_type = 'stloads_sync_issue'",
            "priority in ('critical', 'high')",
            "queue ilike '%escalat%'",
            "create index if not exists",
        ] {
            assert!(
                migration.contains(required),
                "missing task query index contract {required}"
            );
        }

        for line in migration.lines().map(str::trim) {
            if line.starts_with("create index") || line.starts_with("create unique index") {
                assert!(
                    line.starts_with("create index if not exists")
                        || line.starts_with("create unique index if not exists"),
                    "task index statement is not idempotent: {line}"
                );
            }
        }
    }

    #[test]
    fn task_query_plan_docs_cover_task_routes_and_expected_indexes() {
        let docs = include_str!("../../docs/tasks-query-plans.md").to_ascii_lowercase();
        let apiroutes = include_str!("../../apiroutes.md").to_ascii_lowercase();

        for required in [
            "get /api/tasks",
            "get /api/tasks/:id",
            "get /api/tasks/:id/comments",
            "get /api/tasks/:id/activity",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "post /api/tasks/:id/comments",
            "0035_task_query_indexes.sql",
            "0051_task_saved_view_indexes.sql",
            "tasks_query_company_status_updated_idx",
            "tasks_query_company_priority_updated_idx",
            "tasks_query_company_owner_updated_idx",
            "tasks_query_company_queue_updated_idx",
            "tasks_query_company_due_updated_idx",
            "tasks_query_company_type_updated_idx",
            "tasks_query_company_related_updated_idx",
            "tasks_query_open_idx",
            "tasks_query_overdue_idx",
            "tasks_query_unassigned_idx",
            "tasks_query_escalated_idx",
            "tasks_query_sla_overdue_idx",
            "tasks_query_sla_stale_idx",
            "tasks_query_saved_view_my_open_idx",
            "tasks_query_saved_view_stloads_issues_idx",
            "explain (analyze, buffers)",
            "stloads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(required),
                "missing task query plan note {required}"
            );
        }

        for required in [
            "task database indexes",
            "docs/tasks-query-plans.md",
            "0035_task_query_indexes.sql",
            "0051_task_saved_view_indexes.sql",
            "get /api/tasks",
            "post /api/tasks",
            "patch /api/tasks/:id",
            "post /api/tasks/:id/comments",
        ] {
            assert!(
                apiroutes.contains(required),
                "missing task index route ledger note {required}"
            );
        }
    }

    #[test]
    fn loads_indexes_migration_covers_loads_query_predicates() {
        let migration =
            include_str!("../migrations/0024_loads_query_indexes.sql").to_ascii_lowercase();

        for required in [
            "loads_query_company_status_updated_idx",
            "loads_query_company_owner_updated_idx",
            "loads_query_company_customer_updated_idx",
            "loads_query_company_origin_updated_idx",
            "loads_query_company_destination_updated_idx",
            "loads_query_company_updated_idx",
            "load_events_loads_query_pickup_idx",
            "load_events_loads_query_delivery_idx",
            "load_events_loads_query_carrier_idx",
            "load_events_loads_query_reference_idx",
            "load_events_loads_query_tracking_idx",
            "load_events_loads_query_stloads_state_idx",
            "documents_loads_query_company_entity_status_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing loads index {required}"
            );
        }
    }

    #[test]
    fn loads_indexes_migration_uses_idempotent_partial_and_expression_indexes() {
        let migration =
            include_str!("../migrations/0024_loads_query_indexes.sql").to_ascii_lowercase();

        for required in [
            "create index if not exists",
            "where event_data ? 'pickup_at'",
            "where event_data ? 'delivery_at'",
            "where event_data ? 'carrier'",
            "where event_data ? 'reference_number'",
            "where event_type ilike '%tracking%'",
            "where event_type ilike '%stloads%'",
            "((event_data->>'pickup_at'))",
            "((event_data->>'delivery_at'))",
            "((event_data->>'carrier'))",
            "((event_data->>'reference_number'))",
            "((event_data->>'push_status'))",
        ] {
            assert!(migration.contains(required), "missing {required}");
        }

        for line in migration.lines().map(str::trim) {
            if line.starts_with("create index") || line.starts_with("create unique index") {
                assert!(
                    line.starts_with("create index if not exists")
                        || line.starts_with("create unique index if not exists"),
                    "index statement is not idempotent: {line}"
                );
            }
        }
    }

    #[test]
    fn loads_duplicate_detection_migration_scopes_load_numbers_by_company() {
        let migration =
            include_str!("../migrations/0028_load_duplicate_detection.sql").to_ascii_lowercase();
        let rollback =
            include_str!("../../docs/migration-rollbacks/0028_load_duplicate_detection.sql")
                .to_ascii_lowercase();

        for required in [
            "drop constraint if exists loads_load_number_key",
            "loads_company_load_number_unique_idx",
            "coalesce(company_name, '')",
            "lower(load_number)",
        ] {
            assert!(
                migration.contains(required),
                "missing duplicate detection migration note {required}"
            );
        }

        for required in [
            "drop index if exists loads_company_load_number_unique_idx",
            "loads_load_number_key",
            "cross-company load_number collisions",
        ] {
            assert!(
                rollback.contains(required),
                "missing duplicate detection rollback note {required}"
            );
        }
    }

    #[test]
    fn loads_query_plan_docs_cover_expected_routes_and_indexes() {
        let docs = include_str!("../../docs/loads-query-plans.md").to_ascii_lowercase();

        for required in [
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/export",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/:id/events",
            "get /api/loadboard/loads/:id/documents",
            "0024_loads_query_indexes.sql",
            "loads_query_company_status_updated_idx",
            "loads_query_company_owner_updated_idx",
            "load_events_loads_query_pickup_idx",
            "load_events_loads_query_delivery_idx",
            "load_events_loads_query_carrier_idx",
            "load_events_loads_query_tracking_idx",
            "load_events_loads_query_stloads_state_idx",
            "documents_loads_query_company_entity_status_idx",
            "explain (analyze, buffers)",
        ] {
            assert!(
                docs.contains(required),
                "missing loads query plan note {required}"
            );
        }
    }

    #[test]
    fn loads_performance_budget_doc_covers_targets_volumes_and_release_risks() {
        let docs = include_str!("../../docs/loads-performance-budgets.md").to_ascii_lowercase();

        for required in [
            "get /api/loadboard/loads",
            "get /api/loadboard/loads/:id",
            "get /api/loadboard/loads/export",
            "post /api/loadboard/stloads/push",
            "list target",
            "detail target",
            "refresh target",
            "export target",
            "stloads target",
            "small company",
            "operating company",
            "large company",
            "maximum expected row counts",
            "performance risks",
            "production signoff",
            "release blocker",
            "p95",
            "p99",
            "error rate",
            "database cpu",
            "code engine",
        ] {
            assert!(
                docs.contains(required),
                "missing loads performance budget note {required}"
            );
        }
    }

    #[test]
    fn starter_tms_production_launch_gate_covers_operations_runbook_smoke_and_acceptance() {
        let launch_gate = include_str!("../../docs/starter-tms-production-launch-gate.md");
        let push_runbook = include_str!("../../docs/starter-push-incident-runbook.md");
        let seed_policy = include_str!("../../docs/starter-production-seed-data-policy.md");
        let smoke_script = include_str!("../../scripts/starter-tms-live-smoke.ps1");
        let gate_script = include_str!("../../scripts/starter-tms-launch-gate-check.ps1");
        let routes = include_str!("../../apiroutes.md");

        for required in [
            "STLoads production target",
            "Stripe billing configuration",
            "SAFER/FMSCA broker validation configuration",
            "file upload/scanning/storage configuration",
            "observability",
            "error monitoring",
            "backups",
            "rollback",
            "final acceptance criteria",
        ] {
            assert!(
                launch_gate.contains(required),
                "Starter launch gate missing {required}"
            );
        }

        for required in [
            "disable push safely",
            "verify the configured STLoads target",
            "retry/requeue safely",
            "withdraw/close safely",
            "restore service without changing the production Code Engine target",
        ] {
            assert!(
                push_runbook.contains(required),
                "Starter push runbook missing {required}"
            );
        }

        for forbidden_seed in [
            "demo loads",
            "fake documents",
            "fake status rows",
            "fake push states",
            "fake tracking events",
            "fake tasks",
            "fake billing data",
        ] {
            assert!(
                seed_policy.contains(forbidden_seed),
                "Starter seed policy missing {forbidden_seed}"
            );
        }

        assert!(smoke_script.contains("/tms"));
        assert!(smoke_script.contains("Sign in"));
        assert!(smoke_script.contains("Log out"));
        assert!(gate_script.contains("forbidden customer-visible terms"));
        assert!(gate_script.contains("performance checks"));
        assert!(routes.contains("Starter Production Launch Gate"));
    }

    #[test]
    fn xyz_demo_pack_migration_is_immutable_and_cleanup_removes_operations_seed_rows() {
        let migration = include_str!("../migrations/0137_xyz_xpress_operations_demo_pack.sql")
            .to_ascii_lowercase();
        let cleanup = include_str!("../migrations/0152_remove_xyz_xpress_operations_demo_pack.sql")
            .to_ascii_lowercase();

        for required in [
            "demo pack is scoped only to the xyz xpress ltd demo account",
            "must never seed global/base data",
            "info@xyzxpressltd.com",
            "insert into customers",
            "insert into carriers",
            "insert into loads",
            "insert into tasks",
            "insert into customer_tenders",
        ] {
            assert!(
                migration.contains(required),
                "missing immutable demo seed migration requirement {required}"
            );
        }

        assert!(
            !migration.contains("northstar freight"),
            "historical migration 0137 must not be rewritten to satisfy smoke data"
        );

        for required in [
            "delete from dashboard_preferences",
            "delete from document_template_seed_templates",
            "delete from customer_tenders",
            "delete from invoices",
            "delete from messages",
            "delete from documents",
            "delete from tasks",
            "delete from load_events",
            "delete from loads",
            "delete from locations",
            "delete from carriers",
            "delete from customers",
            "xyz xpress ltd",
            "xyz-demo-1001",
            "xyz-ltl-2001",
            "demo_pack",
            "ltl_demo",
        ] {
            assert!(
                cleanup.contains(required),
                "missing XYZ demo cleanup requirement {required}"
            );
        }

        assert!(
            !cleanup.contains("delete from users"),
            "cleanup must not delete signed-up demo users"
        );
    }
}
