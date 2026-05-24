use std::{env, net::SocketAddr};

const DASHBOARD_CONFIG_ERROR_PREFIX: &str = "dashboard configuration invalid";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppConfig {
    pub bind_addr: SocketAddr,
    pub database_url: Option<String>,
    pub database_schema: Option<String>,
    pub run_migrations: bool,
    pub cookie_secure: bool,
    pub loadboard_base_url: String,
    pub dev_admin_password: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigValidationError {
    pub key: &'static str,
    pub message: &'static str,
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
            loadboard_base_url: env::var("LOADBOARD_BASE_URL")
                .ok()
                .and_then(optional_env_value)
                .unwrap_or_else(|| DEFAULT_LOADBOARD_BASE_URL.to_string()),
            dev_admin_password: env::var("DEV_ADMIN_PASSWORD")
                .ok()
                .and_then(optional_env_value),
        }
    }

    pub fn validate_dashboard_startup(&self) -> Result<(), Vec<ConfigValidationError>> {
        let mut errors = Vec::new();

        if self
            .database_url
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
        {
            errors.push(ConfigValidationError {
                key: "DATABASE_URL",
                message: "dashboard database configuration is required",
            });
        }

        if self
            .database_schema
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
        {
            errors.push(ConfigValidationError {
                key: "DATABASE_SCHEMA",
                message: "dashboard database schema is required",
            });
        }

        if !self.run_migrations {
            errors.push(ConfigValidationError {
                key: "RUN_MIGRATIONS",
                message: "dashboard migrations must be explicitly enabled for startup validation",
            });
        }

        if !self.cookie_secure {
            errors.push(ConfigValidationError {
                key: "COOKIE_SECURE",
                message: "dashboard auth cookies must be secure in production",
            });
        }

        if !is_valid_dashboard_url(&self.loadboard_base_url) {
            errors.push(ConfigValidationError {
                key: "LOADBOARD_BASE_URL",
                message: "dashboard loadboard configuration must be an http or https URL",
            });
        }

        if let Some(password) = self.dev_admin_password.as_deref() {
            if password.trim().len() < 8 {
                errors.push(ConfigValidationError {
                    key: "DEV_ADMIN_PASSWORD",
                    message: "developer admin bootstrap password must be at least 8 characters",
                });
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn dashboard_startup_error_message(errors: &[ConfigValidationError]) -> String {
        let details = errors
            .iter()
            .map(|error| format!("{}: {}", error.key, error.message))
            .collect::<Vec<_>>()
            .join("; ");
        format!("{DASHBOARD_CONFIG_ERROR_PREFIX}: {details}")
    }
}

pub const DEFAULT_LOADBOARD_BASE_URL: &str =
    "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud";

fn optional_env_value(value: String) -> Option<String> {
    let trimmed = value.trim().trim_matches('"').to_string();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(trimmed)
    }
}

fn is_valid_dashboard_url(value: &str) -> bool {
    let trimmed = value.trim();
    (trimmed.starts_with("https://") || trimmed.starts_with("http://"))
        && !trimmed.contains(char::is_whitespace)
        && trimmed.len() > "https://".len()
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
            loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
            dev_admin_password: None,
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

    #[test]
    fn defaults_loadboard_base_url_to_stloads_portal() {
        env::remove_var("LOADBOARD_BASE_URL");

        let config = AppConfig::from_env();

        assert_eq!(config.loadboard_base_url, DEFAULT_LOADBOARD_BASE_URL);
    }

    #[test]
    fn reads_optional_developer_admin_password() {
        env::set_var("DEV_ADMIN_PASSWORD", "dev-secret");

        let config = AppConfig::from_env();

        env::remove_var("DEV_ADMIN_PASSWORD");

        assert_eq!(config.dev_admin_password.as_deref(), Some("dev-secret"));
    }

    #[test]
    fn dashboard_startup_validation_accepts_required_production_config() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 8080)),
            database_url: Some("postgres://user:pass@db.example.com:5432/loadboard".to_string()),
            database_schema: Some("saber_tms".to_string()),
            run_migrations: true,
            cookie_secure: true,
            loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
            dev_admin_password: Some("strong-password".to_string()),
        };

        assert_eq!(config.validate_dashboard_startup(), Ok(()));
    }

    #[test]
    fn dashboard_startup_validation_rejects_missing_dashboard_config() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 8080)),
            database_url: None,
            database_schema: None,
            run_migrations: false,
            cookie_secure: false,
            loadboard_base_url: "not a url".to_string(),
            dev_admin_password: Some("short".to_string()),
        };

        let errors = config.validate_dashboard_startup().unwrap_err();
        let keys = errors.iter().map(|error| error.key).collect::<Vec<_>>();

        assert_eq!(
            keys,
            vec![
                "DATABASE_URL",
                "DATABASE_SCHEMA",
                "RUN_MIGRATIONS",
                "COOKIE_SECURE",
                "LOADBOARD_BASE_URL",
                "DEV_ADMIN_PASSWORD"
            ]
        );

        let message = AppConfig::dashboard_startup_error_message(&errors);
        assert!(message.contains("dashboard configuration invalid"));
        assert!(message.contains("DATABASE_URL"));
        assert!(message.contains("COOKIE_SECURE"));
    }
}
