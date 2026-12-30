//! Creates an Internal Admin `Account` on the system Role: Division "System" x Position "Super Admin".
//! The only way to make an `Account` (docs/modules/admin-auth/flow.md).
//!
//! Usage: `bun run --cwd apps/core-api create-admin <email> <name>`. The password is typed in the
//! terminal without echo and is never an argument or an environment variable (S03).

use std::io::IsTerminal;

use anyhow::Context;
use core_api::{CreateAdminError, CreateAdminInput, create_admin};
use secrecy::SecretString;
use sqlx::postgres::PgPoolOptions;

const USAGE: &str = "usage: create_admin <email> <name>";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing .env file is normal on a server (G06).
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt().init();

    let mut args = std::env::args().skip(1);
    let (Some(email), Some(name), None) = (args.next(), args.next(), args.next()) else {
        anyhow::bail!(USAGE);
    };
    anyhow::ensure!(
        std::io::stdin().is_terminal(),
        "create_admin reads the password from a terminal and does not accept a pipe"
    );
    let password = rpassword::prompt_password("Password (12 to 128 characters): ")?;
    let repeated = rpassword::prompt_password("Repeat the password: ")?;
    anyhow::ensure!(password == repeated, "the two passwords differ");

    // Only the database is needed, so the command does not read the rest of `Config`.
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .context("connect to Postgres")?;

    let created = create_admin(
        &db,
        CreateAdminInput {
            email,
            name,
            password: SecretString::from(password),
        },
    )
    .await
    .map_err(|error| match error {
        // The message names the rule, never the value.
        CreateAdminError::InvalidInput(_)
        | CreateAdminError::EmailTaken
        | CreateAdminError::SystemNameTaken => anyhow::anyhow!("{error}"),
        other => anyhow::Error::from(other).context("create the account"),
    })?;
    tracing::info!(account_id = %created.account_id, email = %created.email, "admin account created");
    Ok(())
}
