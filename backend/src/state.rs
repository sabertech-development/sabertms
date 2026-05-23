use crate::config::AppConfig;
use crate::loadboard::client::LoadboardClient;
use crate::middleware::rate_limit::RateLimiter;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: Option<PgPool>,
    pub search_rate_limiter: RateLimiter,
    pub loadboard_client: LoadboardClient,
}
