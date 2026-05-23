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

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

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
    MIGRATOR.run(pool).await
}

pub async fn activate_developer_admin(pool: &PgPool, password: &str) -> Result<(), sqlx::Error> {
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
    fn auth_registration_migration_seeds_disabled_developer_admin() {
        let migration =
            include_str!("../migrations/0009_auth_registration.sql").to_ascii_lowercase();

        assert!(migration.contains("add column if not exists company_name"));
        assert!(migration.contains("add column if not exists phone"));
        assert!(migration.contains("add column if not exists trial_expires_at"));
        assert!(migration.contains("'admin'"));
        assert!(migration.contains("true"));
        assert!(migration.contains("search_admin"));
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
}
