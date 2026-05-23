use sqlx::{postgres::PgPoolOptions, PgPool};

pub async fn connect(database_url: Option<&str>) -> Result<Option<PgPool>, sqlx::Error> {
    match database_url {
        Some(url) => PgPoolOptions::new()
            .max_connections(8)
            .connect(url)
            .await
            .map(Some),
        None => Ok(None),
    }
}
