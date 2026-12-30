//! The UAT seed: one Internal Admin on a local `_uat_` database, with a random password and a TOTP
//! secret that only a `0600` file holds (BR18–BR22). A UAT run signs in with it; nobody types a password.
//! Design: docs/modules/admin-auth/flow.md → UAT seed command.

use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{ErrorKind, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    str::FromStr,
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use pasetors::{
    keys::{Generate, SymmetricKey},
    version4::V4,
};
use secrecy::{ExposeSecret, SecretString};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

use platform::{
    audit::{self, AuditEntry},
    auth::SecretSealer,
};

use super::{
    bootstrap::{CreateAdminError, CreateAdminInput, create_admin_with_source},
    error::AdminAuthError,
    mfa::new_secret,
    service::AdminAuthService,
};
use crate::permission::Actor;

/// The fixed fixture email (BR19). The admin smoke spec reads it from the file, not from here.
const UAT_ADMIN_EMAIL: &str = "uat-admin@example.test";
const UAT_ADMIN_NAME: &str = "UAT Admin";
const AUDIT_SOURCE: &str = "uat_seed";
/// The hosts BR18 accepts. `[::1]` is how a URL writes `::1`.
const LOCAL_HOSTS: [&str; 4] = ["localhost", "127.0.0.1", "::1", "[::1]"];

/// What the seed made. `Debug` is safe: it holds no password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededAdmin {
    pub account_id: Uuid,
    pub email: String,
    pub file: PathBuf,
}

/// A refusal or a failure. No message holds the `DATABASE_URL` or the password (S03).
#[derive(Debug, thiserror::Error)]
pub enum UatSeedError {
    #[error("UAT_TOPIC must be kebab-case, for example uat-admin-seed")]
    Topic,
    #[error("DATABASE_URL must be a postgres URL that names its host and its database")]
    Url,
    #[error("DATABASE_URL must name localhost, 127.0.0.1, or ::1, and no socket")]
    Host,
    #[error("the database name must contain _uat_")]
    NotUat,
    #[error("{0} must be a real folder, not a symlink or a file")]
    Folder(PathBuf),
    #[error("{0} exists; use a new UAT database and topic")]
    FileExists(PathBuf),
    #[error("write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("connect to the UAT database")]
    Connect(#[source] sqlx::Error),
    #[error(transparent)]
    Create(#[from] CreateAdminError),
    #[error("make the password or the TOTP secret")]
    Random,
    #[error("store the second factor")]
    Mfa,
    #[error("the file task failed")]
    Task,
}

/// Seeds the UAT admin on the database that `database_url` names. Every check runs before the
/// connection, so a refusal leaves no row and no file (flow.md → UAT seed command).
pub async fn seed_uat_admin(
    database_url: &str,
    root: &Path,
    topic: &str,
    sealer: &SecretSealer,
) -> Result<SeededAdmin, UatSeedError> {
    check_topic(topic)?;
    let options = check_database_url(database_url)?;
    // The pool uses the checked options, never the raw URL again (BR18).
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .map_err(UatSeedError::Connect)?;
    seed(&db, root, topic, sealer).await
}

/// The URL checks of BR18. The raw URL must name its host and its database, so `PGHOST` and
/// `PGDATABASE` cannot fill them. The parsed options are checked after every query parameter
/// (`?host=`, `?hostaddr=`, `?dbname=`), and a socket path never passes.
fn check_database_url(raw: &str) -> Result<PgConnectOptions, UatSeedError> {
    let url = url::Url::parse(raw).map_err(|_| UatSeedError::Url)?;
    let named = matches!(url.scheme(), "postgres" | "postgresql")
        && url.host_str().is_some_and(|host| !host.is_empty())
        && !url.path().trim_start_matches('/').is_empty();
    if !named {
        return Err(UatSeedError::Url);
    }
    let options = PgConnectOptions::from_str(raw).map_err(|_| UatSeedError::Url)?;
    // sqlx connects to `hostaddr` instead of the host and has no getter for it, so any value in the
    // URL is refused here.
    let moves_address = url.query_pairs().any(|(key, _)| key == "hostaddr");
    if moves_address || options.get_socket().is_some() || !LOCAL_HOSTS.contains(&options.get_host())
    {
        return Err(UatSeedError::Host);
    }
    if !options
        .get_database()
        .is_some_and(|name| name.contains("_uat_"))
    {
        return Err(UatSeedError::NotUat);
    }
    // `PGHOSTADDR` fills the same field from the environment, so pin it to this machine.
    let loopback: IpAddr = if options.get_host().contains(':') {
        Ipv6Addr::LOCALHOST.into()
    } else {
        Ipv4Addr::LOCALHOST.into()
    };
    Ok(options.hostaddr(loopback))
}

/// Kebab-case only, so the topic cannot leave `.uat/` (BR20, AB19).
fn check_topic(topic: &str) -> Result<(), UatSeedError> {
    let kebab = topic.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    });
    if kebab {
        Ok(())
    } else {
        Err(UatSeedError::Topic)
    }
}

/// Everything after the URL check, on a pool the caller opened. Tests call it with the
/// `#[sqlx::test]` pool, whose database name has no `_uat_`.
async fn seed(
    db: &PgPool,
    root: &Path,
    topic: &str,
    sealer: &SecretSealer,
) -> Result<SeededAdmin, UatSeedError> {
    check_topic(topic)?;
    let uat = root.join(".uat");
    let folder = uat.join(topic);
    let file = folder.join("admin.env");

    // Before the database: a refusal here leaves no `Account` (BR21).
    let paths = (uat.clone(), folder.clone(), file.clone());
    blocking(move || {
        check_folder(&paths.0)?;
        check_folder(&paths.1)?;
        check_free(&paths.2)
    })
    .await?;

    let text = new_password()?;
    let for_file = SecretString::from(text.clone());
    let input = CreateAdminInput {
        email: UAT_ADMIN_EMAIL.to_owned(),
        name: UAT_ADMIN_NAME.to_owned(),
        password: SecretString::from(text),
    };
    let totp_secret = new_secret().map_err(|_| UatSeedError::Random)?;
    let created = create_admin_with_source(db, input, Some(AUDIT_SOURCE)).await?;
    store_mfa(db, sealer, created.account_id, &totp_secret)
        .await
        .map_err(|error| {
            tracing::error!(error = ?error, "could not store the second factor");
            UatSeedError::Mfa
        })?;

    let target = file.clone();
    blocking(move || {
        make_folder(&uat)?;
        make_folder(&folder)?;
        write_credentials(&target, &for_file, &totp_secret)
    })
    .await?;

    Ok(SeededAdmin {
        account_id: created.account_id,
        email: created.email,
        file,
    })
}

/// The `Account` is ready to sign in with a code: a UAT run does not repeat the enrollment.
async fn store_mfa(
    db: &PgPool,
    sealer: &SecretSealer,
    account_id: Uuid,
    secret: &SecretString,
) -> Result<(), AdminAuthError> {
    let mut tx = db.begin().await?;
    AdminAuthService::seed_confirmed_mfa(&mut tx, sealer, account_id, secret).await?;
    let entry = AuditEntry::new(&Actor::system(), "admin_auth.mfa_enroll", account_id)
        .with_payload(serde_json::json!({ "source": AUDIT_SOURCE }));
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(())
}

/// 32 random bytes in base64url without padding: 43 characters (BR19, within BR1).
fn new_password() -> Result<String, UatSeedError> {
    let key = SymmetricKey::<V4>::generate().map_err(|_| UatSeedError::Random)?;
    Ok(URL_SAFE_NO_PAD.encode(key.as_bytes()))
}

/// Runs file work off the async runtime (C01).
async fn blocking<T, F>(work: F) -> Result<T, UatSeedError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, UatSeedError> + Send + 'static,
{
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| UatSeedError::Task)?
}

/// `path` is missing or a real folder. A symlink fails, also one that points at a folder.
fn check_folder(path: &Path) -> Result<(), UatSeedError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_dir() => Ok(()),
        Ok(_) => Err(UatSeedError::Folder(path.to_owned())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(source) => Err(write_error(path, source)),
    }
}

/// Nothing exists at `path`, not even a dangling symlink (BR21).
fn check_free(path: &Path) -> Result<(), UatSeedError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(UatSeedError::FileExists(path.to_owned())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(source) => Err(write_error(path, source)),
    }
}

/// Makes a missing folder with mode `0700`. An existing one is checked again and set to `0700`:
/// the UAT trace in it records the typed password (ADR 0009 §6).
fn make_folder(path: &Path) -> Result<(), UatSeedError> {
    match DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            check_folder(path)?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                .map_err(|source| write_error(path, source))
        }
        Err(source) => Err(write_error(path, source)),
    }
}

/// Opens `path` as a new file with mode `0600` and writes the three lines (BR20, BR21). The open
/// is one call, so no window exists with a wider mode or an overwrite.
fn write_credentials(
    path: &Path,
    password: &SecretString,
    totp_secret: &SecretString,
) -> Result<(), UatSeedError> {
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|source| match source.kind() {
            ErrorKind::AlreadyExists => UatSeedError::FileExists(path.to_owned()),
            _ => write_error(path, source),
        })?;
    // Separate writes, so no formatted copy of a secret stays in memory.
    for part in [
        b"UAT_ADMIN_EMAIL=".as_slice(),
        UAT_ADMIN_EMAIL.as_bytes(),
        b"\nUAT_ADMIN_PASSWORD=",
        password.expose_secret().as_bytes(),
        b"\nUAT_ADMIN_TOTP_SECRET=",
        totp_secret.expose_secret().as_bytes(),
        b"\n",
    ] {
        out.write_all(part)
            .map_err(|source| write_error(path, source))?;
    }
    out.sync_all().map_err(|source| write_error(path, source))
}

fn write_error(path: &Path, source: std::io::Error) -> UatSeedError {
    UatSeedError::Write {
        path: path.to_owned(),
        source,
    }
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "a test of files: nothing else runs on its runtime"
)]
mod tests {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        path::{Path, PathBuf},
        sync::{Arc, Mutex},
    };

    use secrecy::SecretString;
    use sqlx::PgPool;
    use tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt};
    use uuid::Uuid;

    use super::{
        UAT_ADMIN_EMAIL, UatSeedError, check_database_url, check_topic, seed, seed_uat_admin,
        write_credentials,
    };
    use crate::modules::admin::auth::{
        bootstrap::CreateAdminError,
        service::{LoginInput, LoginOutcome, VerifyMfaInput},
        test_support::{code, sealer, service},
    };
    use platform::auth::password::verify;

    /// A scratch repo root under the system temp folder, removed on drop.
    struct Root(PathBuf);

    impl Root {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("uat-seed-test-{}", Uuid::now_v7()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn env_file(&self, topic: &str) -> PathBuf {
            self.0.join(".uat").join(topic).join("admin.env")
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The email, the password, and the TOTP secret of an `admin.env` file.
    fn read_env(path: &Path) -> (String, String, String) {
        let text = fs::read_to_string(path).unwrap();
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(&format!("{key}=")))
                .unwrap()
                .to_owned()
        };
        (
            value("UAT_ADMIN_EMAIL"),
            value("UAT_ADMIN_PASSWORD"),
            value("UAT_ADMIN_TOTP_SECRET"),
        )
    }

    async fn accounts(pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM admin_accounts")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    // ---- BR18: the database guard ----

    #[tokio::test]
    async fn refuses_a_database_without_uat_in_its_name() {
        let root = Root::new();
        let url = "postgres://me:hunter2-secret@localhost:5432/aksara_dev";

        let error = seed_uat_admin(url, &root.0, "topic", &sealer())
            .await
            .unwrap_err();

        assert!(matches!(error, UatSeedError::NotUat), "{error:?}");
        assert!(!error.to_string().contains("hunter2"), "{error}");
        assert!(!root.0.join(".uat").exists());
    }

    #[test]
    fn refuses_a_remote_host_and_a_socket_path() {
        for url in [
            "postgres://db.example.com/aksara_uat_x",
            "postgres://10.0.0.5:5432/aksara_uat_x",
            "postgres://%2Ftmp/aksara_uat_x",
            "postgres://localhost.example.com/aksara_uat_x",
        ] {
            let error = check_database_url(url).unwrap_err();
            assert!(matches!(error, UatSeedError::Host), "{url}: {error:?}");
        }
    }

    #[test]
    fn refuses_query_parameters_that_move_the_host_or_the_database() {
        let cases = [
            ("postgres://localhost/aksara_uat_x?host=/tmp", "host"),
            (
                "postgres://localhost/aksara_uat_x?host=db.example.com",
                "host",
            ),
            (
                "postgres://localhost/aksara_uat_x?hostaddr=10.0.0.5",
                "host",
            ),
            ("postgres://localhost/aksara_uat_x?dbname=aksara_dev", "db"),
        ];
        for (url, kind) in cases {
            let error = check_database_url(url).unwrap_err();
            let expected = match kind {
                "host" => matches!(error, UatSeedError::Host),
                _ => matches!(error, UatSeedError::NotUat),
            };
            assert!(expected, "{url}: {error:?}");
        }
    }

    #[test]
    fn an_accepted_url_connects_to_the_loopback_address_only() {
        let options = check_database_url("postgres://localhost/aksara_uat_x").unwrap();

        let url = sqlx::ConnectOptions::to_url_lossy(&options);

        assert!(
            url.query_pairs()
                .any(|(key, value)| key == "hostaddr" && value == "127.0.0.1"),
            "PGHOSTADDR could still move the connection"
        );
    }

    #[test]
    fn refuses_a_url_without_a_host_or_a_database() {
        for url in [
            "postgres:///aksara_uat_x",
            "postgres://localhost",
            "postgres://localhost/",
            "mysql://localhost/aksara_uat_x",
            "not a url with hunter2-secret",
        ] {
            let error = check_database_url(url).unwrap_err();
            assert!(matches!(error, UatSeedError::Url), "{url}: {error:?}");
            assert!(!error.to_string().contains("hunter2"), "{error}");
        }
    }

    #[test]
    fn accepts_a_local_uat_database() {
        for url in [
            "postgres://localhost/aksara_dev_uat_x",
            "postgres://me:pw@127.0.0.1:5432/aksara_dev_uat_x",
            "postgresql://[::1]/aksara_dev_uat_x",
        ] {
            let options = check_database_url(url).unwrap();
            assert_eq!(options.get_database(), Some("aksara_dev_uat_x"), "{url}");
        }
    }

    // ---- BR20: the topic and the file ----

    #[test]
    fn refuses_an_empty_or_unsafe_topic() {
        for topic in ["", "../x", "a/b", "Upper", "a_b", "-a", "a-", "a--b", ".."] {
            let error = check_topic(topic).unwrap_err();
            assert!(matches!(error, UatSeedError::Topic), "{topic:?}: {error:?}");
        }
        check_topic("uat-admin-seed").unwrap();
    }

    #[sqlx::test]
    async fn seeds_one_super_admin_with_a_43_character_password(pool: PgPool) {
        let root = Root::new();

        let seeded = seed(&pool, &root.0, "topic", &sealer()).await.unwrap();

        assert_eq!(seeded.email, UAT_ADMIN_EMAIL);
        assert_eq!(seeded.file, root.env_file("topic"));
        let (email, password, _) = read_env(&seeded.file);
        assert_eq!(email, UAT_ADMIN_EMAIL);
        assert_eq!(password.chars().count(), 43);
        let (hash, super_admin): (String, bool) = sqlx::query_as(
            "SELECT a.password_hash, p.is_system
               FROM admin_accounts a
               JOIN admin_roles r ON r.id = a.role_id
               JOIN admin_positions p ON p.id = r.position_id
              WHERE a.id = $1",
        )
        .bind(seeded.account_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(super_admin);
        assert!(verify(SecretString::from(password), hash).await);
    }

    #[sqlx::test]
    async fn the_seeded_account_signs_in_with_the_code_of_the_file(pool: PgPool) {
        let root = Root::new();
        let seeded = seed(&pool, &root.0, "topic", &sealer()).await.unwrap();
        let (email, password, totp) = read_env(&seeded.file);
        let svc = service(&pool);

        let outcome = svc
            .login(LoginInput {
                email,
                password: SecretString::from(password),
                ip: None,
                user_agent: None,
            })
            .await
            .unwrap();
        let LoginOutcome::MfaRequired(challenge) = outcome else {
            panic!("the seeded Account must need a code");
        };
        let session = svc
            .verify_mfa(VerifyMfaInput {
                challenge_token: challenge.token,
                code: code(&SecretString::from(totp), 0),
                ip: None,
                user_agent: None,
            })
            .await;

        assert!(session.is_ok(), "{session:?}");
    }

    #[sqlx::test]
    async fn writes_the_file_with_mode_0600_in_a_0700_folder(pool: PgPool) {
        let root = Root::new();

        let seeded = seed(&pool, &root.0, "topic", &sealer()).await.unwrap();

        assert_eq!(mode(&seeded.file), 0o600);
        assert_eq!(mode(&root.0.join(".uat").join("topic")), 0o700);
        assert_eq!(mode(&root.0.join(".uat")), 0o700);
    }

    #[sqlx::test]
    async fn tightens_an_existing_topic_folder_to_0700(pool: PgPool) {
        // A UAT run may make `.uat/<topic>/` first; its trace must not stay readable by others.
        let root = Root::new();
        let folder = root.0.join(".uat").join("topic");
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

        seed(&pool, &root.0, "topic", &sealer()).await.unwrap();

        assert_eq!(mode(&folder), 0o700);
    }

    #[sqlx::test]
    async fn refuses_a_symlinked_uat_folder(pool: PgPool) {
        let root = Root::new();
        let outside = Root::new();
        symlink(&outside.0, root.0.join(".uat")).unwrap();

        let error = seed(&pool, &root.0, "topic", &sealer()).await.unwrap_err();

        assert!(matches!(error, UatSeedError::Folder(_)), "{error:?}");
        assert_eq!(accounts(&pool).await, 0);
        assert!(fs::read_dir(&outside.0).unwrap().next().is_none());
    }

    #[sqlx::test]
    async fn the_password_and_the_totp_secret_reach_only_the_file(pool: PgPool) {
        // AB20 / S03: the log and the returned value never hold the password.
        let root = Root::new();
        let logged = Arc::new(Mutex::new(String::new()));
        let _guard = platform::test_support::capture_logs(
            tracing_subscriber::registry().with(Capture(Arc::clone(&logged))),
        );

        let seeded = seed(&pool, &root.0, "topic", &sealer()).await.unwrap();

        let (_, password, totp) = read_env(&seeded.file);
        let logged = logged.lock().unwrap().clone();
        assert!(!logged.is_empty(), "the capture must see the log");
        let payloads: Vec<serde_json::Value> = sqlx::query_scalar("SELECT payload FROM audit_logs")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(payloads.len(), 2);
        let audited = format!("{payloads:?}");
        for value in [&password, &totp] {
            assert!(!logged.contains(value), "{logged}");
            assert!(!format!("{seeded:?}").contains(value));
            assert!(!audited.contains(value), "{audited}");
        }
    }

    // ---- BR21: a second run changes nothing ----

    #[sqlx::test]
    async fn an_existing_file_stops_the_run_before_the_database(pool: PgPool) {
        let root = Root::new();
        let dir = root.0.join(".uat").join("topic");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("admin.env"), "kept").unwrap();

        let error = seed(&pool, &root.0, "topic", &sealer()).await.unwrap_err();

        assert!(matches!(error, UatSeedError::FileExists(_)), "{error:?}");
        assert_eq!(fs::read_to_string(dir.join("admin.env")).unwrap(), "kept");
        assert_eq!(accounts(&pool).await, 0);

        // A dangling symlink is an entry too.
        let other = root.0.join(".uat").join("other");
        fs::create_dir(&other).unwrap();
        symlink(root.0.join("missing"), other.join("admin.env")).unwrap();
        let error = seed(&pool, &root.0, "other", &sealer()).await.unwrap_err();
        assert!(matches!(error, UatSeedError::FileExists(_)), "{error:?}");
        assert_eq!(accounts(&pool).await, 0);
    }

    #[sqlx::test]
    async fn an_existing_email_leaves_no_file(pool: PgPool) {
        let root = Root::new();
        let first = seed(&pool, &root.0, "first", &sealer()).await.unwrap();
        let before = fs::read_to_string(&first.file).unwrap();

        let error = seed(&pool, &root.0, "second", &sealer()).await.unwrap_err();

        assert!(
            matches!(error, UatSeedError::Create(CreateAdminError::EmailTaken)),
            "{error:?}"
        );
        assert!(!root.env_file("second").exists());
        assert_eq!(fs::read_to_string(&first.file).unwrap(), before);
        assert_eq!(accounts(&pool).await, 1);
    }

    #[test]
    fn the_writer_refuses_a_file_made_after_the_check() {
        let root = Root::new();
        let path = root.0.join("admin.env");
        fs::write(&path, "kept").unwrap();
        let any = SecretString::from("x".repeat(43));

        let error = write_credentials(&path, &any, &any).unwrap_err();

        assert!(matches!(error, UatSeedError::FileExists(_)), "{error:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "kept");
    }

    // ---- BR22 ----

    #[sqlx::test]
    async fn the_audit_row_names_the_uat_seed_source(pool: PgPool) {
        let root = Root::new();

        seed(&pool, &root.0, "topic", &sealer()).await.unwrap();

        let payload: serde_json::Value = sqlx::query_scalar(
            "SELECT payload FROM audit_logs WHERE action = 'admin_auth.account_create'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(payload["source"], "uat_seed");
    }

    /// Collects every tracing event as text.
    struct Capture(Arc<Mutex<String>>);

    impl<S: tracing::Subscriber> Layer<S> for Capture {
        fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
            struct Visit<'a>(&'a mut String);
            impl tracing::field::Visit for Visit<'_> {
                fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
                    self.0.push_str(&format!("{}={v:?} ", f.name()));
                }
            }
            if let Ok(mut out) = self.0.lock() {
                event.record(&mut Visit(&mut out));
            }
        }
    }
}
