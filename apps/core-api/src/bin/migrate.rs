//! Applies pending migrations to `DATABASE_URL`, then exits. Run it before the new API starts.

use anyhow::Context;
use core_api::{config::Config, migrations::MIGRATOR};
use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing .env file is normal on a server (G06).
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt().init();

    let config = Config::from_env()?;
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(config.database_url.expose_secret())
        .await
        .context("connect to Postgres")?;
    MIGRATOR.run(&db).await.context("apply migrations")?;
    tracing::info!("migrations applied");
    Ok(())
}
