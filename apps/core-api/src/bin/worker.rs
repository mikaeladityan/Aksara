//! Worker process: runs job handlers and (on one instance) cron schedules. Never serves HTTP.

use std::time::Duration;

use anyhow::Context;
use core_api::{AppState, config::Config};
use platform::{
    config::{self, LogFormat},
    db,
};
use redis::aio::ConnectionManagerConfig;
use secrecy::ExposeSecret;

/// The redis crate default is 500 ms. A queue poll runs a Lua script and can pass that on a busy
/// host; each timeout then costs a worker restart. The API keeps the default to fail fast.
const REDIS_RESPONSE_TIMEOUT: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing .env file is normal in production, where the platform sets env vars (G06).
    let _ = dotenvy::dotenv();
    config::init_tracing(LogFormat::from_env()?);

    let config = Config::from_env()?;
    let db = db::connect_runtime(&config.database_url, config.db_max_connections).await?;
    let client = redis::Client::open(config.redis_url.expose_secret())
        .context("REDIS_URL is not a Redis URL")?;
    let redis = client
        .get_connection_manager_with_config(
            ConnectionManagerConfig::new().set_response_timeout(Some(REDIS_RESPONSE_TIMEOUT)),
        )
        .await
        .context("connect to Redis")?;

    let state = AppState::new(db, redis, config)?;
    tracing::info!("worker started");
    core_api::run_worker(state).await
}
