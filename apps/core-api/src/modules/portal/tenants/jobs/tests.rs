//! The mail jobs: what each mail says, when a job stops, and that a mail leaves at most once.

use std::sync::Arc;

use apalis::prelude::{Attempt, BoxDynError, Data};
use futures::future::join_all;
use platform::{
    auth::TokenCodec,
    mail::{Mail, MailError, fakes::FakeMailer},
    test_support::runtime_role_pool,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{ClosedMailJob, InvitationMailJob, closed_mail, invitation_mail};
use crate::{
    config::Config,
    modules::portal::{auth::PortalMailService, tenants::mail::TenantMailService},
};

const ORIGIN: &str = "https://portal.example.test";
const TENANT_NAME: &str = "Hadiah: evil.example";
const INVITER: &str = "Menang Hadiah";
const EMAIL: &str = "sari@example.test";

/// The service as the worker runs it: the runtime role (S17).
fn service(pool: &PgPool, mailer: Arc<FakeMailer>) -> Data<TenantMailService> {
    let db = runtime_role_pool(pool);
    let tokens = TokenCodec::new(&Config::for_tests().token_key).unwrap();
    let mail = PortalMailService::new(db.clone(), tokens, mailer, ORIGIN);
    Data::new(TenantMailService::new(db, mail))
}

struct Seed {
    tenant: Uuid,
    account: Uuid,
    invitation: Uuid,
}

/// A Lembaga with the typed name, its Pemilik, and an open invitation of `EMAIL`.
async fn seed(pool: &PgPool) -> Seed {
    let seed = Seed {
        tenant: Uuid::now_v7(),
        account: Uuid::now_v7(),
        invitation: Uuid::now_v7(),
    };
    sqlx::query(
        "INSERT INTO tenants (id, name, kind, city_code) VALUES ($1, $2, 'course', '35.78')",
    )
    .bind(seed.tenant)
    .bind(TENANT_NAME)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO portal_accounts (id, email, name) VALUES ($1, 'budi@example.test', $2)",
    )
    .bind(seed.account)
    .bind(INVITER)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ($1, uuidv7(), $2, ARRAY['owner'], 1)",
    )
    .bind(seed.tenant)
    .bind(seed.account)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO portal_invitations (tenant_id, id, email, roles, invited_by, expires_at)
         VALUES ($1, $2, $3, ARRAY['teacher'], $4, now() + interval '7 days')",
    )
    .bind(seed.tenant)
    .bind(seed.invitation)
    .bind(EMAIL)
    .bind(seed.account)
    .execute(pool)
    .await
    .unwrap();
    seed
}

async fn invite(
    service: &Data<TenantMailService>,
    seed: &Seed,
    invitation_id: Uuid,
    mail_id: Uuid,
) -> Result<(), BoxDynError> {
    let job = InvitationMailJob {
        tenant_id: seed.tenant,
        invitation_id,
        mail_id,
        tries: 0,
    };
    invitation_mail(job, service.clone(), Attempt::new_with_value(0)).await
}

async fn close_notice(
    service: &Data<TenantMailService>,
    seed: &Seed,
    mail_id: Uuid,
) -> Result<(), BoxDynError> {
    let job = ClosedMailJob {
        tenant_id: seed.tenant,
        account_id: seed.account,
        mail_id,
        tries: 0,
    };
    closed_mail(job, service.clone(), Attempt::new_with_value(0)).await
}

fn only(mailer: &FakeMailer) -> Mail {
    let [mail] = &mailer.sent()[..] else {
        panic!("one mail expected, got {}", mailer.sent().len());
    };
    mail.clone()
}

/// BR10, AB9: no name of the Lembaga, of the inviter, or of the recipient.
fn assert_neutral(mail: &Mail) {
    for text in [&mail.subject, &mail.body] {
        for typed in ["Hadiah", "evil.example", "Menang", "sari", "budi"] {
            assert!(!text.contains(typed), "{typed} in {text}");
        }
    }
    assert!(mail.body.contains(&format!("{ORIGIN}/")), "{}", mail.body);
    assert_eq!(
        mail.body.matches("://").count(),
        mail.body.matches(ORIGIN).count(),
        "{}",
        mail.body
    );
}

#[sqlx::test]
async fn the_invitation_mail_holds_no_typed_text(pool: PgPool) {
    // AC4, AB9, BR10
    let seed = seed(&pool).await;
    let mailer = Arc::new(FakeMailer::default());

    invite(
        &service(&pool, mailer.clone()),
        &seed,
        seed.invitation,
        Uuid::now_v7(),
    )
    .await
    .unwrap();

    let mail = only(&mailer);
    assert_eq!(mail.to, EMAIL);
    assert_eq!(mail.subject, "Anda diundang ke sebuah Lembaga di Aksara");
    // The link leads to the invitation itself (flow.md, "Invite and accept").
    assert_eq!(
        mail.body,
        format!(
            "Halo,\n\n\
             Anda punya undangan ke sebuah Lembaga di Aksara.\n\
             Untuk melihat siapa yang mengundang, buka undangan ini dan masuk dengan email ini:\n\
             {ORIGIN}/invitations/{}\n\n\
             Belum punya akun? Daftar dengan email ini:\n{ORIGIN}/register\n\
             Setelah mendaftar, undangan ada di halaman beranda.\n\n\
             Undangan berakhir dalam 7 hari.\n\
             Jika Anda tidak menunggu undangan ini, abaikan email ini.\n",
            seed.invitation
        )
    );
    assert_neutral(&mail);
}

#[sqlx::test]
async fn the_close_mail_goes_to_the_owner_and_holds_no_typed_text(pool: PgPool) {
    // AC14, AB11, BR10, BR20
    let seed = seed(&pool).await;
    let mailer = Arc::new(FakeMailer::default());

    close_notice(&service(&pool, mailer.clone()), &seed, Uuid::now_v7())
        .await
        .unwrap();

    let mail = only(&mailer);
    assert_eq!(mail.to, "budi@example.test");
    assert_eq!(mail.subject, "Lembaga Anda di Aksara ditutup");
    assert!(mail.body.contains("30 hari"), "{}", mail.body);
    assert_neutral(&mail);
}

#[sqlx::test]
async fn the_invitation_mail_stops_when_the_invitation_ended_or_the_lembaga_closed(pool: PgPool) {
    // BR12, BR20
    let seed = seed(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let run = |id| invite(&service, &seed, id, Uuid::now_v7());

    run(Uuid::now_v7()).await.unwrap();
    for change in [
        "UPDATE portal_invitations SET status = 'withdrawn', ended_at = now()",
        "UPDATE portal_invitations SET status = 'open', ended_at = NULL,
                expires_at = now() - interval '1 second'",
        "UPDATE portal_invitations SET expires_at = now() + interval '1 day'",
    ] {
        sqlx::query(change).execute(&pool).await.unwrap();
        if change.ends_with("'1 day'") {
            sqlx::query("UPDATE tenants SET closed_at = now()")
                .execute(&pool)
                .await
                .unwrap();
        }
        run(seed.invitation).await.unwrap();
    }

    assert!(mailer.sent().is_empty(), "{}", mailer.sent().len());
    let claims: i64 = sqlx::query_scalar("SELECT count(*) FROM mail_deliveries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(claims, 0);
}

#[sqlx::test]
async fn a_repeated_job_sends_one_mail(pool: PgPool) {
    // J03, T08
    let seed = seed(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let (first, second) = (Uuid::now_v7(), Uuid::now_v7());

    let invitations =
        join_all((0..10).map(|_| invite(&service, &seed, seed.invitation, first))).await;
    let notices = join_all((0..10).map(|_| close_notice(&service, &seed, second))).await;

    assert!(invitations.iter().chain(&notices).all(Result::is_ok));
    assert_eq!(mailer.sent().len(), 2);
}

#[sqlx::test]
async fn a_refused_mail_waits_in_the_outbox_with_the_same_mail_id(pool: PgPool) {
    // J03, J05
    let seed = seed(&pool).await;
    let mailer = Arc::new(FakeMailer::default());
    let service = service(&pool, mailer.clone());
    let (first, second) = (Uuid::now_v7(), Uuid::now_v7());

    mailer.fail_next(MailError::Refused);
    invite(&service, &seed, seed.invitation, first)
        .await
        .unwrap();
    mailer.fail_next(MailError::Refused);
    close_notice(&service, &seed, second).await.unwrap();

    let waiting: Vec<(String, serde_json::Value)> =
        sqlx::query_as("SELECT queue, payload FROM outbox_jobs ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    let queues: Vec<&str> = waiting.iter().map(|(queue, _)| queue.as_str()).collect();
    assert_eq!(
        queues,
        [
            "portal_tenants.invitation_mail",
            "portal_tenants.closed_mail"
        ]
    );
    for ((_, payload), mail_id) in waiting.iter().zip([first, second]) {
        assert_eq!(payload["mail_id"], mail_id.to_string());
        assert_eq!(payload["tries"], 1);
    }
    assert!(mailer.sent().is_empty());
}
