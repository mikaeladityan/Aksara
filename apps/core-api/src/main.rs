use anyhow::Context;
use core_api::{AppState, config::Config};
use platform::{
    config::{self, LogFormat},
    db,
    serve::serve,
};
use secrecy::ExposeSecret;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing .env file is normal in production, where the platform sets env vars (G06).
    let _ = dotenvy::dotenv();
    config::init_tracing(LogFormat::from_env()?);

    let config = Config::from_env()?;
    let db = db::connect_runtime(&config.database_url, config.db_max_connections).await?;

    let redis = apalis_redis::connect(config.redis_url.expose_secret())
        .await
        .context("connect to Redis")?;

    let addr = config.listen_addr;
    let state = AppState::new(db, redis, config)?;
    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("bind {addr}"))?;
    tracing::info!(%addr, "API listening");

    serve(
        listener,
        core_api::app(state),
        platform::shutdown::signal(),
        core_api::STOP_LIMIT,
    )
    .await?;
    Ok(())
}
