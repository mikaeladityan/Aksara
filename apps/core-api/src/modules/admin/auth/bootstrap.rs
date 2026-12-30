//! The create-admin command and the UAT seed: the only ways to make an Internal Admin `Account`
//! in this module, and the only writers of the system Division, Position, and Role (OR8). All rows are
//! made in one transaction (D03). There is no endpoint and no registration.

use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use uuid::Uuid;

use super::{model::NewAccount, repository};
use crate::permission::Actor;
use platform::{
    audit::{self, AuditEntry},
    auth::{PasswordError, password},
};

/// What the operator types. `Debug` hides the password.
#[derive(Debug)]
pub struct CreateAdminInput {
    pub email: String,
    pub name: String,
    pub password: SecretString,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedAdmin {
    pub account_id: Uuid,
    pub email: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateAdminError {
    /// The message names the rule, never the value (S03).
    #[error("invalid input: {0}")]
    InvalidInput(&'static str),
    #[error("an account with this email exists")]
    EmailTaken,
    /// The name "System" or "Super Admin" belongs to a row that is no system record. The command never
    /// changes one (OR8); fix it in the database by hand.
    #[error(
        "the Division \"System\" or the Position \"Super Admin\" exists and is no system record"
    )]
    SystemNameTaken,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Password(#[from] PasswordError),
}

/// Makes the system Role (Division "System" x Position "Super Admin") when it is missing, then the
/// `Account` on it and its audit row. An empty database also gets the first normal Positions.
pub async fn create_admin(
    db: &PgPool,
    input: CreateAdminInput,
) -> Result<CreatedAdmin, CreateAdminError> {
    create_admin_with_source(db, input, None).await
}

/// `create_admin` with an audit source. Only the UAT seed passes `Some` (BR22); the payload then
/// names it, so a seeded `Account` in a wrong database is easy to trace.
pub(crate) async fn create_admin_with_source(
    db: &PgPool,
    input: CreateAdminInput,
    source: Option<&'static str>,
) -> Result<CreatedAdmin, CreateAdminError> {
    let email = input.email.trim().to_lowercase();
    let name = input.name.trim().to_owned();
    validate(&email, &name, &input.password)?;
    // Hash before the transaction, so the transaction stays short.
    let password_hash = password::hash_new(input.password, &[&email, &name])
        .await
        .map_err(|error| match error {
            PasswordError::TooCommon => CreateAdminError::InvalidInput(
                "the password is a common one, or only the email or the name",
            ),
            other => CreateAdminError::Password(other),
        })?;

    let mut tx = db.begin().await?;
    let role_id = repository::ensure_system_role(&mut tx)
        .await?
        .ok_or(CreateAdminError::SystemNameTaken)?;
    let account_id = Uuid::now_v7();
    repository::insert_account(
        &mut tx,
        &NewAccount {
            id: account_id,
            role_id,
            email: &email,
            name: &name,
            password_hash: &password_hash,
        },
    )
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(db) if db.constraint() == Some("admin_accounts_email_uq") => {
            CreateAdminError::EmailTaken
        }
        _ => CreateAdminError::Db(error),
    })?;
    let payload = match source {
        Some(source) => serde_json::json!({ "role_id": role_id, "source": source }),
        None => serde_json::json!({ "role_id": role_id }),
    };
    let entry = AuditEntry::new(&Actor::system(), "admin_auth.account_create", account_id)
        .with_payload(payload);
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(CreatedAdmin { account_id, email })
}

fn validate(email: &str, name: &str, password: &SecretString) -> Result<(), CreateAdminError> {
    let valid_email = (3..=254).contains(&email.len())
        && email.matches('@').count() == 1
        && !email.starts_with('@')
        && !email.ends_with('@')
        && !email.chars().any(char::is_whitespace);
    if !valid_email {
        return Err(CreateAdminError::InvalidInput("email"));
    }
    if !(1..=120).contains(&name.chars().count()) {
        return Err(CreateAdminError::InvalidInput(
            "name must have 1 to 120 characters",
        ));
    }
    if !(12..=128).contains(&password.expose_secret().chars().count()) {
        return Err(CreateAdminError::InvalidInput(
            "password must have 12 to 128 characters",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use secrecy::SecretString;
    use sqlx::PgPool;

    use super::{CreateAdminError, CreateAdminInput, create_admin, create_admin_with_source};
    use crate::modules::admin::auth::test_support::seed_account;
    use platform::auth::password::{needs_rehash, verify};

    const PASSWORD: &str = "a long enough password";

    fn input(email: &str) -> CreateAdminInput {
        CreateAdminInput {
            email: email.to_owned(),
            name: "First Admin".to_owned(),
            password: SecretString::from(PASSWORD.to_owned()),
        }
    }

    async fn count(pool: &PgPool, table: &'static str) -> i64 {
        // The table names below are literals in this file, never user input.
        let sql = match table {
            "divisions" => "SELECT count(*) FROM admin_divisions",
            "positions" => "SELECT count(*) FROM admin_positions",
            "roles" => "SELECT count(*) FROM admin_roles",
            "accounts" => "SELECT count(*) FROM admin_accounts",
            _ => "SELECT count(*) FROM audit_logs",
        };
        sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
    }

    #[sqlx::test]
    async fn a_common_password_is_refused_and_writes_nothing(pool: PgPool) {
        // AB25 / BR32
        for password in ["password1234", "First Admin 1", "Aksara2026!!"] {
            let error = create_admin(
                &pool,
                CreateAdminInput {
                    password: SecretString::from(password.to_owned()),
                    ..input("root@example.com")
                },
            )
            .await
            .unwrap_err();

            assert!(
                matches!(error, CreateAdminError::InvalidInput(_)),
                "{password}: {error:?}"
            );
        }
        assert_eq!(count(&pool, "accounts").await, 0);
    }

    #[sqlx::test]
    async fn it_makes_the_system_role_the_account_and_one_audit_row(pool: PgPool) {
        let created = create_admin(&pool, input("  Root@Example.COM "))
            .await
            .unwrap();

        assert_eq!(created.email, "root@example.com");
        let row: (String, bool, String, String) = sqlx::query_as(
            "SELECT a.name, p.is_system, p.name, d.name
               FROM admin_accounts a
               JOIN admin_roles r ON r.id = a.role_id
               JOIN admin_positions p ON p.id = r.position_id
               JOIN admin_divisions d ON d.id = r.division_id
              WHERE a.id = $1",
        )
        .bind(created.account_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            row,
            (
                "First Admin".to_owned(),
                true,
                "Super Admin".to_owned(),
                "System".to_owned()
            )
        );
        let hash: String =
            sqlx::query_scalar("SELECT password_hash FROM admin_accounts WHERE id = $1")
                .bind(created.account_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(!needs_rehash(&hash));
        assert!(verify(SecretString::from(PASSWORD.to_owned()), hash).await);
        let audit: (String, uuid::Uuid, Option<serde_json::Value>) =
            sqlx::query_as("SELECT action, actor_id, payload FROM audit_logs")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(audit.0, "admin_auth.account_create");
        assert_eq!(
            audit.1,
            uuid::Uuid::nil(),
            "the command runs as the system actor"
        );
        assert!(!audit.2.unwrap().to_string().contains(PASSWORD));
    }

    #[sqlx::test]
    async fn the_cli_audit_row_has_no_source(pool: PgPool) {
        // BR22: only the UAT seed names its source; the CLI rows keep their shape.
        create_admin(&pool, input("root@example.com"))
            .await
            .unwrap();
        create_admin_with_source(&pool, input("seed@example.com"), Some("uat_seed"))
            .await
            .unwrap();

        let payloads: Vec<serde_json::Value> = sqlx::query_scalar(
            "SELECT payload FROM audit_logs WHERE action = 'admin_auth.account_create' ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(payloads.len(), 2);
        assert!(payloads[0].get("source").is_none(), "{}", payloads[0]);
        assert_eq!(payloads[1]["source"], "uat_seed");
    }

    #[sqlx::test]
    async fn a_second_account_reuses_the_system_role(pool: PgPool) {
        create_admin(&pool, input("one@example.com")).await.unwrap();
        create_admin(&pool, input("two@example.com")).await.unwrap();

        assert_eq!(count(&pool, "divisions").await, 1);
        assert_eq!(count(&pool, "positions").await, 5);
        assert_eq!(count(&pool, "roles").await, 1);
        assert_eq!(count(&pool, "accounts").await, 2);
    }

    #[sqlx::test]
    async fn a_duplicate_email_fails_and_leaves_nothing_behind(pool: PgPool) {
        // The command makes the system Role before it hits the unique index of the email.
        // The whole transaction rolls back, so no system row remains.
        seed_account(&pool, "taken@example.com", &[], false).await;
        let divisions_before = count(&pool, "divisions").await;
        let positions_before = count(&pool, "positions").await;

        let result = create_admin(&pool, input("Taken@Example.com")).await;

        assert!(
            matches!(result, Err(CreateAdminError::EmailTaken)),
            "{result:?}"
        );
        assert_eq!(count(&pool, "divisions").await, divisions_before);
        assert_eq!(count(&pool, "positions").await, positions_before);
        assert_eq!(count(&pool, "audit").await, 0);
    }

    #[sqlx::test]
    async fn a_normal_row_with_a_system_name_is_never_changed(pool: PgPool) {
        sqlx::query("INSERT INTO admin_divisions (id, name) VALUES ($1, 'system')")
            .bind(uuid::Uuid::now_v7())
            .execute(&pool)
            .await
            .unwrap();

        let result = create_admin(&pool, input("root@example.com")).await;

        assert!(
            matches!(result, Err(CreateAdminError::SystemNameTaken)),
            "{result:?}"
        );
        let system: bool = sqlx::query_scalar("SELECT is_system FROM admin_divisions")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(!system);
        assert_eq!(count(&pool, "accounts").await, 0);
        assert_eq!(count(&pool, "positions").await, 0);
    }

    #[sqlx::test]
    async fn invalid_input_creates_nothing_and_never_echoes_the_password(pool: PgPool) {
        let cases = [
            ("bad", "First Admin", PASSWORD),
            ("a@b@c.com", "First Admin", PASSWORD),
            ("root@example.com", "   ", PASSWORD),
            ("root@example.com", "First Admin", "short"),
            ("root@example.com", "First Admin", &"x".repeat(129)),
        ];

        for (email, name, password) in cases {
            let result = create_admin(
                &pool,
                CreateAdminInput {
                    email: email.to_owned(),
                    name: name.to_owned(),
                    password: SecretString::from(password.to_owned()),
                },
            )
            .await;

            let error = result.unwrap_err();
            assert!(
                matches!(error, CreateAdminError::InvalidInput(_)),
                "{email}: {error:?}"
            );
            assert!(!format!("{error} {error:?}").contains(password) || password.len() < 6);
        }
        assert_eq!(count(&pool, "accounts").await, 0);
        assert_eq!(count(&pool, "divisions").await, 0);
    }

    #[test]
    fn the_input_debug_output_hides_the_password() {
        let debug = format!("{:?}", input("root@example.com"));

        assert!(!debug.contains(PASSWORD), "{debug}");
    }
}
