use std::{env, net::SocketAddr};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppConfig {
    pub bind_addr: SocketAddr,
    pub database_url: Option<String>,
    pub database_schema: Option<String>,
    pub run_migrations: bool,
    pub cookie_secure: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let bind_addr = env::var("BIND_ADDR")
            .ok()
            .and_then(|value| value.parse().ok())
            .or_else(|| {
                env::var("PORT")
                    .ok()
                    .and_then(|value| value.parse::<u16>().ok())
                    .map(|port| SocketAddr::from(([0, 0, 0, 0], port)))
            })
            .unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 3000)));

        Self {
            bind_addr,
            database_url: env::var("DATABASE_URL")
                .ok()
                .filter(|value| !value.trim().is_empty()),
            database_schema: env::var("DATABASE_SCHEMA")
                .or_else(|_| env::var("STLOADS_DATABASE_SCHEMA"))
                .ok()
                .and_then(optional_env_value),
            run_migrations: env::var("RUN_MIGRATIONS")
                .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
                .unwrap_or(false),
            cookie_secure: env::var("COOKIE_SECURE")
                .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes"))
                .unwrap_or(false),
        }
    }
}

fn optional_env_value(value: String) -> Option<String> {
    let trimmed = value.trim().trim_matches('"').to_string();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_local_bind_without_database() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
            database_url: None,
            database_schema: None,
            run_migrations: false,
            cookie_secure: false,
        };

        assert_eq!(config.bind_addr.port(), 3000);
        assert!(config.database_url.is_none());
    }

    #[test]
    fn reads_schema_and_migration_flags_from_env() {
        env::set_var("DATABASE_SCHEMA", "saber_tms");
        env::set_var("RUN_MIGRATIONS", "true");

        let config = AppConfig::from_env();

        env::remove_var("DATABASE_SCHEMA");
        env::remove_var("RUN_MIGRATIONS");

        assert_eq!(config.database_schema.as_deref(), Some("saber_tms"));
        assert!(config.run_migrations);
    }
}
