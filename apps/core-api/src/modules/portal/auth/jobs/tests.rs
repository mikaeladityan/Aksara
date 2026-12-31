//! The mail jobs: what each mail says, when a job stops, and that a mail leaves at most once.

use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};

use apalis::prelude::{AbortError, Attempt, BoxDynError, Data};
use futures::future::join_all;
use platform::{
    auth::TokenCodec,
    mail::{Mail, MailError, Mailer, fakes::FakeMailer},
    test_support::{capture_logs, runtime_role_pool},
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    AccountExistsMailJob, ConfirmationMailJob, PasswordChangedMailJob, ResetMailJob,
    account_exists_mail, confirmation_mail, password_changed_mail, reset_mail,
};
use crate::{config::Config, modules::portal::auth::mail::PortalMailService};

const ORIGIN: &str = "https://portal.example.test";
const EMAIL: &str = "budi@example.test";
const TYPED_NAME: &str = "Menang hadiah www.promo.example";

fn tokens() -> TokenCodec {
    TokenCodec::new(&Config::for_tests().token_key).unwrap()
}

/// The service as the worker runs it: the runtime role (S17).
fn service(pool: &PgPool, mailer: Arc<dyn Mailer>) -> Data<PortalMailService> {
    let db = runtime_role_pool(pool);
    Data::new(PortalMailService::new(db, tokens(), mailer, ORIGIN))
}

async fn registration(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO portal_registrations (id, email, name, expires_at)
         VALUES ($1, $2, $3, now() + interval '24 hours')",
    )
    .bind(id)
    .bind(EMAIL)
    .bind(TYPED_NAME)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn account(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO portal_accounts (id, email, name) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(EMAIL)
        .bind(TYPED_NAME)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn reset(pool: &PgPool, account_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO portal_password_resets (account_id, id, expires_at)
         VALUES ($1, $2, now() + interval '30 minutes')",
    )
    .bind(account_id)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn claims(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM mail_deliveries")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn confirm(
    service: &Data<PortalMailService>,
    registration_id: Uuid,
    mail_id: Uuid,
) -> Result<(), BoxDynError> {
    let job = ConfirmationMailJob {
        registration_id,
        mail_id,
        tries: 0,
    };
    confirmation_mail(job, service.clone(), Attempt::new_with_value(0)).await
}

/// The payload that waits in the outbox, newest first, with the seconds until it is due.
async fn waiting(pool: &PgPool) -> Vec<(serde_json::Value, f64)> {
    sqlx::query_as(
        "SELECT payload, extract(epoch FROM run_after - created_at)::float8 FROM outbox_jobs
          WHERE queue = 'portal_auth.confirmation_mail' ORDER BY id DESC",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Runs a job as the worker decodes it.
async fn run_payload(
    service: &Data<PortalMailService>,
    payload: serde_json::Value,
) -> Result<(), BoxDynError> {
    let job: ConfirmationMailJob = serde_json::from_value(payload).unwrap();
    confirmation_mail(job, service.clone(), Attempt::new_with_value(0)).await
}

/// The token of the link that starts with `prefix`.
fn token_after<'a>(body: &'a str, prefix: &str) -> &'a str {
    let (_, rest) = body.split_once(prefix).unwrap_or_else(|| panic!("{body}"));
    rest.split_whitespace().next().unwrap()
}

fn assert_no_typed_text(mail: &Mail) {
    for text in [&mail.subject, &mail.body] {
        assert!(!text.contains("Menang"), "{text}");
        assert!(!text.contains("promo.example"), "{text}");
    }
}

#[sqlx::test]
async fn the_confirmation_mail_links_to_the_configured_portal_with_the_row_id(pool: PgPool) {
    // AC25, AB10, AB12, BR3, BR26
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());

    confirm(&service(&pool, mailer.clone()), id, Uuid::now_v7())
        .await
        .unwrap();

    let [mail] = &mailer.sent()[..] else {
        panic!("one mail expected");
    };
    assert_eq!(mail.to, EMAIL);
    let prefix = format!("{ORIGIN}/register/confirm?token=");
    let token = token_after(&mail.body, &prefix);
    assert_eq!(tokens().verify_registration_link(token).unwrap(), id);
    assert!(mail.body.contains("24 jam"), "{}", mail.body);
    assert!(mail.body.contains("abaikan"), "{}", mail.body);
    assert_no_typed_text(mail);
}

#[sqlx::test]
async fn the_reset_mail_links_to_the_reset_page_for_30_minutes(pool: PgPool) {
    // BR12, BR26, AB10
    let id = reset(&pool, account(&pool).await).await;
    let mailer = Arc::new(FakeMailer::default());
    let job = ResetMailJob {
        reset_id: id,
        mail_id: Uuid::now_v7(),
        tries: 0,
    };

    reset_mail(
        job,
        service(&pool, mailer.clone()),
        Attempt::new_with_value(0),
    )
    .await
    .unwrap();

    let mail = mailer.sent().pop().unwrap();
    assert_eq!(mail.to, EMAIL);
    let token = token_after(&mail.body, &format!("{ORIGIN}/reset-password?token="));
    assert_eq!(tokens().verify_reset_link(token).unwrap(), id);
    assert!(mail.body.contains("30 menit"), "{}", mail.body);
    assert!(mail.body.contains("abaikan"), "{}", mail.body);
    assert_no_typed_text(&mail);
}

#[sqlx::test]
async fn the_account_exists_mail_links_to_the_sign_in_and_the_reset(pool: PgPool) {
    // BR5, BR26
    let account_id = account(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let job = AccountExistsMailJob {
        account_id,
        mail_id: Uuid::now_v7(),
        tries: 0,
    };

    account_exists_mail(
        job,
        service(&pool, mailer.clone()),
        Attempt::new_with_value(0),
    )
    .await
    .unwrap();

    let mail = mailer.sent().pop().unwrap();
    assert_eq!(mail.to, EMAIL);
    assert!(
        mail.body.contains(&format!("{ORIGIN}/login")),
        "{}",
        mail.body
    );
    assert!(
        mail.body.contains(&format!("{ORIGIN}/forgot-password")),
        "{}",
        mail.body
    );
    assert_no_typed_text(&mail);
}

#[sqlx::test]
async fn the_password_notice_links_to_forgot_password(pool: PgPool) {
    // BR14, BR26
    let account_id = account(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let job = PasswordChangedMailJob {
        account_id,
        mail_id: Uuid::now_v7(),
        tries: 0,
    };

    password_changed_mail(
        job,
        service(&pool, mailer.clone()),
        Attempt::new_with_value(0),
    )
    .await
    .unwrap();

    let mail = mailer.sent().pop().unwrap();
    assert_eq!(mail.to, EMAIL);
    assert!(
        mail.body.contains(&format!("{ORIGIN}/forgot-password")),
        "{}",
        mail.body
    );
    assert_no_typed_text(&mail);
}

#[sqlx::test]
async fn a_job_stops_when_its_link_row_is_gone_or_ended(pool: PgPool) {
    // BR4, BR12: used, renewed, or expired
    let account_id = account(&pool).await;
    let expired_reset = reset(&pool, account_id).await;
    sqlx::query(
        "UPDATE portal_password_resets
            SET requested_at = now() - interval '31 minutes', expires_at = now() - interval '1 minute'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());

    confirm(&service, Uuid::now_v7(), Uuid::now_v7())
        .await
        .unwrap();
    for reset_id in [expired_reset, Uuid::now_v7()] {
        let job = ResetMailJob {
            reset_id,
            mail_id: Uuid::now_v7(),
            tries: 0,
        };
        reset_mail(job, service.clone(), Attempt::new_with_value(0))
            .await
            .unwrap();
    }

    assert!(mailer.sent().is_empty());
    assert_eq!(claims(&pool).await, 0);
}

#[sqlx::test]
async fn a_repeated_job_sends_one_mail(pool: PgPool) {
    // AB17, J03, T08: twice, then 10 times in parallel
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let mail_id = Uuid::now_v7();

    confirm(&service, id, mail_id).await.unwrap();
    confirm(&service, id, mail_id).await.unwrap();
    let results = join_all((0..10).map(|_| confirm(&service, id, mail_id))).await;

    assert!(results.iter().all(Result::is_ok));
    assert_eq!(mailer.sent().len(), 1);
    assert_eq!(claims(&pool).await, 1);
}

#[sqlx::test]
async fn ten_parallel_first_runs_send_one_mail(pool: PgPool) {
    // AB17, T08
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let mail_id = Uuid::now_v7();

    let results = join_all((0..10).map(|_| confirm(&service, id, mail_id))).await;

    assert!(results.iter().all(Result::is_ok));
    assert_eq!(mailer.sent().len(), 1);
}

#[sqlx::test]
async fn after_a_clear_refusal_the_retry_sends_one_mail(pool: PgPool) {
    // AB17, J03, J05
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let mail_id = Uuid::now_v7();
    mailer.fail_next(MailError::Refused);

    confirm(&service, id, mail_id).await.unwrap();
    assert_eq!(claims(&pool).await, 0);
    let payload = waiting(&pool).await.remove(0).0;
    assert_eq!(payload["mail_id"], mail_id.to_string(), "the same mail");
    run_payload(&service, payload.clone()).await.unwrap();
    run_payload(&service, payload).await.unwrap();

    assert_eq!(mailer.sent().len(), 1);
}

#[sqlx::test]
async fn a_refused_mail_is_tried_again_for_an_hour_with_growing_pauses(pool: PgPool) {
    // J05: an outage of minutes must not lose the notice of a reset (BR14).
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    mailer.fail_next(MailError::Refused);
    let mut result = confirm(&service, id, Uuid::now_v7()).await;
    let mut pauses = Vec::new();

    while result.is_ok() {
        assert!(pauses.len() < 20, "the retries must end");
        let (payload, pause) = waiting(&pool).await.remove(0);
        pauses.push(pause.round());
        mailer.fail_next(MailError::Refused);
        result = run_payload(&service, payload).await;
    }

    let error = result.unwrap_err();
    assert!(error.downcast_ref::<AbortError>().is_some(), "{error}");
    assert!(
        pauses.windows(2).all(|pair| pair[0] < pair[1]),
        "{pauses:?}"
    );
    let total: f64 = pauses.iter().sum();
    assert!(
        (3600.0..=4000.0).contains(&total),
        "{total} from {pauses:?}"
    );
    assert_eq!(waiting(&pool).await.len(), pauses.len());
    assert_eq!(claims(&pool).await, 0);
    assert!(mailer.sent().is_empty());
}

#[sqlx::test]
async fn a_link_mail_is_not_tried_again_after_its_link_ended(pool: PgPool) {
    // BR3, BR12
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    mailer.fail_next(MailError::Refused);
    confirm(&service, id, Uuid::now_v7()).await.unwrap();
    let payload = waiting(&pool).await.remove(0).0;
    sqlx::query(
        "UPDATE portal_registrations
            SET requested_at = now() - interval '25 hours', expires_at = now() - interval '1 hour'",
    )
    .execute(&pool)
    .await
    .unwrap();

    run_payload(&service, payload).await.unwrap();

    assert!(mailer.sent().is_empty());
    assert_eq!(waiting(&pool).await.len(), 1);
}

#[sqlx::test]
async fn an_unclear_answer_keeps_the_claim_and_ends_the_job(pool: PgPool) {
    // AB17, J03
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let mail_id = Uuid::now_v7();
    mailer.fail_next(MailError::Unclear);

    confirm(&service, id, mail_id).await.unwrap();
    confirm(&service, id, mail_id).await.unwrap();

    assert!(mailer.sent().is_empty());
    assert_eq!(claims(&pool).await, 1);
}

/// Takes the mail and never answers: the process dies behind the SMTP answer.
#[derive(Default)]
struct HangingMailer {
    taken: Mutex<usize>,
}

impl Mailer for HangingMailer {
    fn send<'a>(
        &'a self,
        _mail: &'a Mail,
    ) -> Pin<Box<dyn Future<Output = Result<(), MailError>> + Send + 'a>> {
        *self.taken.lock().unwrap() += 1;
        Box::pin(std::future::pending())
    }
}

#[sqlx::test]
async fn a_run_that_dies_behind_the_send_is_not_repeated(pool: PgPool) {
    // AB17, J03
    let id = registration(&pool).await;
    let mailer = Arc::new(HangingMailer::default());
    let service = service(&pool, mailer.clone());
    let mail_id = Uuid::now_v7();

    let died =
        tokio::time::timeout(Duration::from_millis(500), confirm(&service, id, mail_id)).await;
    assert!(died.is_err());
    tokio::time::timeout(Duration::from_secs(5), confirm(&service, id, mail_id))
        .await
        .expect("the second run does not send")
        .unwrap();

    assert_eq!(*mailer.taken.lock().unwrap(), 1);
}

#[sqlx::test]
async fn a_mail_that_can_never_be_sent_gives_up_at_once(pool: PgPool) {
    // J05
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    mailer.fail_next(MailError::Invalid);

    let error = confirm(&service(&pool, mailer), id, Uuid::now_v7())
        .await
        .unwrap_err();

    assert!(error.downcast_ref::<AbortError>().is_some(), "{error}");
}

#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[sqlx::test]
async fn no_log_and_no_job_error_holds_an_address_a_name_or_a_link(pool: PgPool) {
    // AB9, S03
    let id = registration(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let logs = Logs::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let guard = capture_logs(subscriber);

    mailer.fail_next(MailError::Unclear);
    confirm(&service, id, Uuid::now_v7()).await.unwrap();
    // The last pause is over, so the refusal is the error of the job.
    mailer.fail_next(MailError::Refused);
    let last = json!({ "registration_id": id, "mail_id": Uuid::now_v7(), "tries": 100 });
    let error = run_payload(&service, last).await.unwrap_err();
    confirm(&service, id, Uuid::now_v7()).await.unwrap();
    drop(guard);

    let printed = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(!printed.is_empty());
    let sent = mailer.sent().pop().unwrap();
    let token = token_after(&sent.body, &format!("{ORIGIN}/register/confirm?token="));
    for secret in [EMAIL, "Menang", token, ORIGIN] {
        assert!(!printed.contains(secret), "{secret} in {printed}");
        assert!(!error.to_string().contains(secret), "{error}");
    }
}
