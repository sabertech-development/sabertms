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
    pub public_base_url: Option<String>,
    pub database_secret_ref: Option<String>,
    pub session_secret_ref: Option<String>,
    pub stloads_secret_ref: Option<String>,
    pub stloads_provider_enabled: bool,
    pub operations_freeze_mode: bool,
    pub google_maps_api_key: Option<String>,
    pub safer_web_api_key: Option<String>,
    pub code_engine_app_name: Option<String>,
    pub code_engine_project: Option<String>,
    pub code_engine_region: Option<String>,
    pub sabertech_admin_password: Option<String>,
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
            public_base_url: env::var("PUBLIC_BASE_URL")
                .ok()
                .and_then(optional_env_value),
            database_secret_ref: env::var("DATABASE_SECRET_REF")
                .ok()
                .and_then(optional_env_value),
            session_secret_ref: env::var("SESSION_SECRET_REF")
                .ok()
                .and_then(optional_env_value),
            stloads_secret_ref: env::var("STLOADS_SECRET_REF")
                .ok()
                .and_then(optional_env_value),
            stloads_provider_enabled: env::var("STLOADS_PROVIDER_ENABLED")
                .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
                .unwrap_or(true),
            operations_freeze_mode: env::var("OPERATIONS_FREEZE_MODE")
                .map(|value| {
                    matches!(
                        value.as_str(),
                        "1" | "true" | "TRUE" | "yes" | "YES" | "on" | "ON"
                    )
                })
                .unwrap_or(false),
            google_maps_api_key: google_maps_api_key_from_env(),
            safer_web_api_key: safer_web_api_key_from_env(),
            code_engine_app_name: env::var("CODE_ENGINE_APP_NAME")
                .ok()
                .and_then(optional_env_value),
            code_engine_project: env::var("CODE_ENGINE_PROJECT")
                .ok()
                .and_then(optional_env_value),
            code_engine_region: env::var("CODE_ENGINE_REGION")
                .ok()
                .and_then(optional_env_value),
            sabertech_admin_password: env::var("SABERTECH_ADMIN_PASSWORD")
                .ok()
                .and_then(optional_env_value),
            dev_admin_password: env::var("DEV_ADMIN_PASSWORD")
                .ok()
                .and_then(optional_env_value),
        }
    }

    pub fn seeded_sabertech_admin_password(&self) -> Option<&str> {
        self.sabertech_admin_password
            .as_deref()
            .or(self.dev_admin_password.as_deref())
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

        if let Some(password) = self.sabertech_admin_password.as_deref() {
            if !is_valid_sabertech_admin_seed_password(password) {
                errors.push(ConfigValidationError {
                    key: "SABERTECH_ADMIN_PASSWORD",
                    message: "Saber Tech admin bootstrap password must be Admin or at least 12 characters",
                });
            }
        }

        if let Some(password) = self.dev_admin_password.as_deref() {
            if password.trim().len() < 8 {
                errors.push(ConfigValidationError {
                    key: "DEV_ADMIN_PASSWORD",
                    message: "legacy admin bootstrap password must be at least 8 characters",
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

    pub fn validate_operations_production_startup(&self) -> Result<(), Vec<ConfigValidationError>> {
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
                message: "production database URL is required",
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
                message: "production database schema is required",
            });
        }

        if !self.run_migrations {
            errors.push(ConfigValidationError {
                key: "RUN_MIGRATIONS",
                message: "production startup requires explicit migration validation",
            });
        }

        if !self.cookie_secure {
            errors.push(ConfigValidationError {
                key: "COOKIE_SECURE",
                message: "production cookies must be secure",
            });
        }

        if !is_valid_https_url(self.public_base_url.as_deref().unwrap_or("")) {
            errors.push(ConfigValidationError {
                key: "PUBLIC_BASE_URL",
                message: "production public URL must be HTTPS",
            });
        }

        if !validate_required_stloads_code_engine_target(&self.loadboard_base_url) {
            errors.push(ConfigValidationError {
                key: "LOADBOARD_BASE_URL",
                message: "STLoads target must be exactly the approved Code Engine URL",
            });
        }

        for (key, value) in [
            ("DATABASE_SECRET_REF", self.database_secret_ref.as_deref()),
            ("SESSION_SECRET_REF", self.session_secret_ref.as_deref()),
        ] {
            if !is_secret_reference(value) {
                errors.push(ConfigValidationError {
                    key,
                    message: "production secret reference is required",
                });
            }
        }

        if self.stloads_provider_enabled && !is_secret_reference(self.stloads_secret_ref.as_deref())
        {
            errors.push(ConfigValidationError {
                key: "STLOADS_SECRET_REF",
                message: "STLoads provider secret reference is required when provider is enabled",
            });
        }

        match self.sabertech_admin_password.as_deref() {
            Some(password) if is_valid_sabertech_admin_seed_password(password) => {}
            Some(_) => errors.push(ConfigValidationError {
                key: "SABERTECH_ADMIN_PASSWORD",
                message:
                    "Saber Tech admin bootstrap password must be Admin or at least 12 characters",
            }),
            None => errors.push(ConfigValidationError {
                key: "SABERTECH_ADMIN_PASSWORD",
                message: "Saber Tech admin bootstrap password is required",
            }),
        }

        for (key, value) in [
            ("CODE_ENGINE_APP_NAME", self.code_engine_app_name.as_deref()),
            ("CODE_ENGINE_PROJECT", self.code_engine_project.as_deref()),
            ("CODE_ENGINE_REGION", self.code_engine_region.as_deref()),
        ] {
            if value.map(str::trim).unwrap_or("").is_empty() {
                errors.push(ConfigValidationError {
                    key,
                    message: "Code Engine runtime setting is required",
                });
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn operations_production_error_message(errors: &[ConfigValidationError]) -> String {
        let details = errors
            .iter()
            .map(|error| format!("{}: {}", error.key, error.message))
            .collect::<Vec<_>>()
            .join("; ");
        format!("operations production configuration invalid: {details}")
    }
}

pub const REQUIRED_STLOADS_CODE_ENGINE_TARGET: &str =
    "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/";
pub const DEFAULT_LOADBOARD_BASE_URL: &str = REQUIRED_STLOADS_CODE_ENGINE_TARGET;

pub fn validate_required_stloads_code_engine_target(value: &str) -> bool {
    value.trim() == REQUIRED_STLOADS_CODE_ENGINE_TARGET
}

fn optional_env_value(value: String) -> Option<String> {
    let trimmed = value.trim().trim_matches('"').to_string();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(trimmed)
    }
}

fn google_maps_api_key_from_env() -> Option<String> {
    ["GOOGLE_MAPS_API_KEY", "GOOGLE_MAPS_SECRET"]
        .into_iter()
        .find_map(|key| env::var(key).ok().and_then(optional_env_value))
}

fn safer_web_api_key_from_env() -> Option<String> {
    ["SAFER_WEB_API_KEY", "SAFER_WEB_KEY", "SAFER_API_KEY"]
        .into_iter()
        .find_map(|key| env::var(key).ok().and_then(optional_env_value))
}

fn is_valid_dashboard_url(value: &str) -> bool {
    let trimmed = value.trim();
    (trimmed.starts_with("https://") || trimmed.starts_with("http://"))
        && !trimmed.contains(char::is_whitespace)
        && trimmed.len() > "https://".len()
}

fn is_valid_https_url(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.starts_with("https://")
        && !trimmed.contains(char::is_whitespace)
        && trimmed.len() > "https://".len()
}

fn is_secret_reference(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            !value.contains("://")
                && !value.contains('=')
                && !value.to_ascii_lowercase().contains("password")
                && !value.to_ascii_lowercase().contains("token")
                && !value.to_ascii_lowercase().contains("secret_value")
        })
        .unwrap_or(false)
}

fn is_valid_sabertech_admin_seed_password(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed == "Admin" || trimmed.len() >= 12
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn defaults_to_local_bind_without_database() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
            database_url: None,
            database_schema: None,
            run_migrations: false,
            cookie_secure: false,
            loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
            public_base_url: None,
            database_secret_ref: None,
            session_secret_ref: None,
            stloads_secret_ref: None,
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: None,
            code_engine_project: None,
            code_engine_region: None,
            sabertech_admin_password: None,
            dev_admin_password: None,
        };

        assert_eq!(config.bind_addr.port(), 3000);
        assert!(config.database_url.is_none());
    }

    #[test]
    fn reads_schema_and_migration_flags_from_env() {
        let _env_lock = ENV_LOCK.lock().unwrap();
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
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("LOADBOARD_BASE_URL");

        let config = AppConfig::from_env();

        assert_eq!(config.loadboard_base_url, DEFAULT_LOADBOARD_BASE_URL);
        assert_eq!(
            DEFAULT_LOADBOARD_BASE_URL,
            REQUIRED_STLOADS_CODE_ENGINE_TARGET
        );
        assert!(validate_required_stloads_code_engine_target(
            DEFAULT_LOADBOARD_BASE_URL
        ));
    }

    #[test]
    fn reads_optional_developer_admin_password() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("SABERTECH_ADMIN_PASSWORD");
        env::set_var("DEV_ADMIN_PASSWORD", "dev-secret");

        let config = AppConfig::from_env();

        env::remove_var("SABERTECH_ADMIN_PASSWORD");
        env::remove_var("DEV_ADMIN_PASSWORD");

        assert_eq!(config.dev_admin_password.as_deref(), Some("dev-secret"));
    }

    #[test]
    fn reads_sabertech_admin_password_before_legacy_developer_password() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::set_var("SABERTECH_ADMIN_PASSWORD", "sabertech-secret");
        env::set_var("DEV_ADMIN_PASSWORD", "legacy-secret");

        let config = AppConfig::from_env();

        env::remove_var("SABERTECH_ADMIN_PASSWORD");
        env::remove_var("DEV_ADMIN_PASSWORD");

        assert_eq!(
            config.sabertech_admin_password.as_deref(),
            Some("sabertech-secret")
        );
        assert_eq!(
            config.seeded_sabertech_admin_password(),
            Some("sabertech-secret")
        );
    }

    #[test]
    fn reads_operations_freeze_mode_switch_from_env() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::set_var("OPERATIONS_FREEZE_MODE", "on");

        let config = AppConfig::from_env();

        env::remove_var("OPERATIONS_FREEZE_MODE");

        assert!(config.operations_freeze_mode);
    }

    #[test]
    fn reads_google_maps_api_key_from_env_without_requiring_source_control_secret() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::set_var("GOOGLE_MAPS_API_KEY", "test-key");

        let config = AppConfig::from_env();

        env::remove_var("GOOGLE_MAPS_API_KEY");

        assert_eq!(config.google_maps_api_key.as_deref(), Some("test-key"));
    }

    #[test]
    fn reads_google_maps_secret_alias_without_accepting_sync_marker_as_key() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("GOOGLE_MAPS_API_KEY");
        env::set_var("GOOGLE_MAPS_SECRET", "alias-key");
        env::set_var("GOOGLE_MAPS_SECRET_SYNCED_AT", "2026-06-17T23:44:49Z");

        let config = AppConfig::from_env();

        env::remove_var("GOOGLE_MAPS_SECRET");
        env::remove_var("GOOGLE_MAPS_SECRET_SYNCED_AT");

        assert_eq!(config.google_maps_api_key.as_deref(), Some("alias-key"));
    }

    #[test]
    fn ignores_google_maps_secret_sync_marker_without_real_key() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("GOOGLE_MAPS_API_KEY");
        env::remove_var("GOOGLE_MAPS_SECRET");
        env::set_var("GOOGLE_MAPS_SECRET_SYNCED_AT", "2026-06-17T23:44:49Z");

        let config = AppConfig::from_env();

        env::remove_var("GOOGLE_MAPS_SECRET_SYNCED_AT");

        assert_eq!(config.google_maps_api_key, None);
    }

    #[test]
    fn reads_safer_web_api_key_from_supported_env_aliases() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("SAFER_WEB_API_KEY");
        env::set_var("SAFER_WEB_KEY", "safer-alias-key");

        let config = AppConfig::from_env();

        env::remove_var("SAFER_WEB_KEY");

        assert_eq!(config.safer_web_api_key.as_deref(), Some("safer-alias-key"));
    }

    #[test]
    fn ignores_safer_web_sync_marker_without_real_key() {
        let _env_lock = ENV_LOCK.lock().unwrap();
        env::remove_var("SAFER_WEB_API_KEY");
        env::remove_var("SAFER_WEB_KEY");
        env::remove_var("SAFER_API_KEY");
        env::set_var("SAFER_WEB_SECRET_SYNCED_AT", "2026-06-19T12:00:00Z");

        let config = AppConfig::from_env();

        env::remove_var("SAFER_WEB_SECRET_SYNCED_AT");

        assert_eq!(config.safer_web_api_key, None);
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
            public_base_url: Some("https://sabertms.example.com".to_string()),
            database_secret_ref: Some("sabertms-database-url".to_string()),
            session_secret_ref: Some("sabertms-session-key".to_string()),
            stloads_secret_ref: Some("sabertms-stloads-api-key".to_string()),
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: Some("sabertms".to_string()),
            code_engine_project: Some("atmp-os".to_string()),
            code_engine_region: Some("us-south".to_string()),
            sabertech_admin_password: Some("strong-admin-password".to_string()),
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
            public_base_url: None,
            database_secret_ref: None,
            session_secret_ref: None,
            stloads_secret_ref: None,
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: None,
            code_engine_project: None,
            code_engine_region: None,
            sabertech_admin_password: Some("short".to_string()),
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
                "SABERTECH_ADMIN_PASSWORD",
                "DEV_ADMIN_PASSWORD"
            ]
        );

        let message = AppConfig::dashboard_startup_error_message(&errors);
        assert!(message.contains("dashboard configuration invalid"));
        assert!(message.contains("DATABASE_URL"));
        assert!(message.contains("COOKIE_SECURE"));
    }

    #[test]
    fn operations_production_validation_accepts_safe_code_engine_config() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 8080)),
            database_url: Some("postgres://user:pass@db.example.com:5432/loadboard".to_string()),
            database_schema: Some("saber_tms".to_string()),
            run_migrations: true,
            cookie_secure: true,
            loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
            public_base_url: Some("https://sabertms.example.com".to_string()),
            database_secret_ref: Some("sabertms-database-url".to_string()),
            session_secret_ref: Some("sabertms-session-key".to_string()),
            stloads_secret_ref: Some("sabertms-stloads-api-key".to_string()),
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: Some("sabertms".to_string()),
            code_engine_project: Some("atmp-os".to_string()),
            code_engine_region: Some("us-south".to_string()),
            sabertech_admin_password: Some("strong-admin-password".to_string()),
            dev_admin_password: None,
        };

        assert_eq!(config.validate_operations_production_startup(), Ok(()));
    }

    #[test]
    fn operations_production_validation_fails_closed_for_wrong_stloads_target() {
        let mut config = AppConfig {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 8080)),
            database_url: Some("postgres://user:pass@db.example.com:5432/loadboard".to_string()),
            database_schema: Some("saber_tms".to_string()),
            run_migrations: true,
            cookie_secure: true,
            loadboard_base_url:
                "https://stloads-preview.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/"
                    .to_string(),
            public_base_url: Some("https://sabertms.example.com".to_string()),
            database_secret_ref: Some("sabertms-database-url".to_string()),
            session_secret_ref: Some("sabertms-session-key".to_string()),
            stloads_secret_ref: Some("sabertms-stloads-api-key".to_string()),
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: Some("sabertms".to_string()),
            code_engine_project: Some("atmp-os".to_string()),
            code_engine_region: Some("us-south".to_string()),
            sabertech_admin_password: Some("strong-admin-password".to_string()),
            dev_admin_password: None,
        };

        let errors = config.validate_operations_production_startup().unwrap_err();
        assert!(errors.iter().any(|error| {
            error.key == "LOADBOARD_BASE_URL"
                && error.message == "STLoads target must be exactly the approved Code Engine URL"
        }));

        config.loadboard_base_url =
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
                .to_string();
        assert!(!validate_required_stloads_code_engine_target(
            &config.loadboard_base_url
        ));
        assert!(config
            .validate_operations_production_startup()
            .unwrap_err()
            .iter()
            .any(|error| error.key == "LOADBOARD_BASE_URL"));
    }

    #[test]
    fn operations_production_validation_accepts_requested_seeded_sabertech_admin_password() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 8080)),
            database_url: Some("postgres://user:pass@db.example.com:5432/loadboard".to_string()),
            database_schema: Some("saber_tms".to_string()),
            run_migrations: true,
            cookie_secure: true,
            loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
            public_base_url: Some("https://sabertms.example.com".to_string()),
            database_secret_ref: Some("sabertms-database-url".to_string()),
            session_secret_ref: Some("sabertms-session-key".to_string()),
            stloads_secret_ref: Some("sabertms-stloads-api-key".to_string()),
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: Some("sabertms".to_string()),
            code_engine_project: Some("atmp-os".to_string()),
            code_engine_region: Some("us-south".to_string()),
            sabertech_admin_password: Some("Admin".to_string()),
            dev_admin_password: None,
        };

        assert_eq!(config.seeded_sabertech_admin_password(), Some("Admin"));
        assert_eq!(config.validate_operations_production_startup(), Ok(()));
    }

    #[test]
    fn operations_production_validation_rejects_missing_or_unsafe_config() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
            database_url: None,
            database_schema: None,
            run_migrations: false,
            cookie_secure: false,
            loadboard_base_url: "http://stloads.local".to_string(),
            public_base_url: Some("http://sabertms.local".to_string()),
            database_secret_ref: Some("postgres://user:pass@db".to_string()),
            session_secret_ref: Some("token=plain".to_string()),
            stloads_secret_ref: None,
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: None,
            code_engine_project: None,
            code_engine_region: None,
            sabertech_admin_password: None,
            dev_admin_password: None,
        };

        let errors = config.validate_operations_production_startup().unwrap_err();
        let keys = errors.iter().map(|error| error.key).collect::<Vec<_>>();

        assert_eq!(
            keys,
            vec![
                "DATABASE_URL",
                "DATABASE_SCHEMA",
                "RUN_MIGRATIONS",
                "COOKIE_SECURE",
                "PUBLIC_BASE_URL",
                "LOADBOARD_BASE_URL",
                "DATABASE_SECRET_REF",
                "SESSION_SECRET_REF",
                "STLOADS_SECRET_REF",
                "SABERTECH_ADMIN_PASSWORD",
                "CODE_ENGINE_APP_NAME",
                "CODE_ENGINE_PROJECT",
                "CODE_ENGINE_REGION"
            ]
        );
    }

    #[test]
    fn operations_production_validation_redacts_output_to_keys_and_safe_messages() {
        let config = AppConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
            database_url: Some(
                "postgres://actual-user:actual-pass@db.example.com/loadboard".to_string(),
            ),
            database_schema: Some("saber_tms".to_string()),
            run_migrations: true,
            cookie_secure: false,
            loadboard_base_url: "http://stloads.local".to_string(),
            public_base_url: Some("http://sabertms.local".to_string()),
            database_secret_ref: Some(
                "postgres://actual-user:actual-pass@db.example.com/loadboard".to_string(),
            ),
            session_secret_ref: Some("token=raw-secret".to_string()),
            stloads_secret_ref: Some("secret_value=raw-stloads".to_string()),
            stloads_provider_enabled: true,
            operations_freeze_mode: false,
            google_maps_api_key: None,
            safer_web_api_key: None,
            code_engine_app_name: Some("sabertms".to_string()),
            code_engine_project: Some("atmp-os".to_string()),
            code_engine_region: Some("us-south".to_string()),
            sabertech_admin_password: Some("strong-admin-password".to_string()),
            dev_admin_password: None,
        };

        let errors = config.validate_operations_production_startup().unwrap_err();
        let message = AppConfig::operations_production_error_message(&errors);

        assert!(message.contains("operations production configuration invalid"));
        assert!(message.contains("DATABASE_SECRET_REF"));
        assert!(!message.contains("actual-pass"));
        assert!(!message.contains("raw-secret"));
        assert!(!message.contains("raw-stloads"));
        assert!(!message.contains("postgres://actual-user"));
    }
}
