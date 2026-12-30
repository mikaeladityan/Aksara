//! Seeds the one Internal Admin of a UAT run (docs/modules/admin-auth/flow.md → UAT seed command).
//!
//! Usage: `env DATABASE_URL=… MFA_KEY=… UAT_TOPIC=<topic> bun run --cwd apps/core-api uat-seed-admin`.
//! It refuses every database that is not a local `_uat_` one (BR18). The password and the TOTP secret go
//! only to `.uat/<topic>/admin.env` at the repo root (mode 0600), never to the output (BR20).
//! The release job does not build this binary.

use std::path::Path;

use anyhow::Context;
use platform::auth::SecretSealer;
use secrecy::SecretString;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    // No `.env` load: the caller names the UAT database itself, so the dev URL is never a default.
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let topic = std::env::var("UAT_TOPIC").context("UAT_TOPIC is not set")?;
    // The key of the API under test: with another one the API cannot open the TOTP secret.
    let key = SecretString::from(std::env::var("MFA_KEY").context("MFA_KEY is not set")?);
    let sealer = SecretSealer::new(("MFA_KEY", &key), None)?;
    // The repo root, the same one that `apps/admin-web/playwright.config.ts` resolves.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .context("resolve the repo root")?;

    let seeded = core_api::seed_uat_admin(&database_url, &root, &topic, &sealer).await?;
    tracing::info!(
        account_id = %seeded.account_id,
        email = %seeded.email,
        file = %seeded.file.display(),
        "UAT admin seeded"
    );
    Ok(())
}
