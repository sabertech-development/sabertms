use sqlx::{
    migrate::{MigrateError, Migrator},
    postgres::PgPoolOptions,
    PgPool,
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
}
