//! Plain-text mail over SMTP (ADR 0021). A caller learns whether the server surely did not take a
//! mail (`Refused`: send it again) or may have taken it (`Unclear`: never send it twice, J03).

use std::{future::Future, pin::Pin, time::Duration};

use anyhow::Context;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
};
use secrecy::{ExposeSecret, SecretString};

use crate::redact::redacted_debug;

/// Bound of the connection and of the whole exchange of one mail (C04).
const TIMEOUT: Duration = Duration::from_secs(5);

/// One plain-text mail. The body can hold a link with a token, so `Debug` shows no field (S03).
#[derive(Clone)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub body: String,
}

redacted_debug!(Mail);

/// Why a mail did not leave. No variant carries an address, a text, or the server reply (S03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MailError {
    /// The server did not take the mail: a 4xx or 5xx reply, or no connection. A second try cannot
    /// make a double.
    #[error("the mail was refused")]
    Refused,
    /// The server may have taken the mail: a lost connection, a timeout, or an unreadable reply.
    #[error("the outcome of the mail is unknown")]
    Unclear,
    /// The mail cannot be written, for example a bad address. No server was asked, and a second try
    /// gives the same answer.
    #[error("the mail can never be sent")]
    Invalid,
}

/// The mail server. `SmtpMailer` in production, `fakes::FakeMailer` in tests.
pub trait Mailer: Send + Sync {
    fn send<'a>(
        &'a self,
        mail: &'a Mail,
    ) -> Pin<Box<dyn Future<Output = Result<(), MailError>> + Send + 'a>>;
}

#[derive(Clone)]
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl SmtpMailer {
    /// `url` is `smtp://` or `smtps://`, with the login when the server needs one. It opens no
    /// connection. The errors name the variable, never the value (S04).
    pub fn new(url: &SecretString, from: &str) -> anyhow::Result<Self> {
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(url.expose_secret())
            // The source is dropped: it can quote the URL with its password.
            .map_err(|_| anyhow::anyhow!("SMTP_URL is not a valid smtp:// or smtps:// address"))?
            .timeout(Some(TIMEOUT))
            .build();
        let from = from
            .parse()
            .context("MAIL_FROM is not a mail address such as `Name <a@example.com>`")?;
        Ok(Self { transport, from })
    }

    async fn deliver(&self, mail: &Mail) -> Result<(), MailError> {
        let to: Mailbox = mail.to.parse().map_err(|_| MailError::Invalid)?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(&mail.subject)
            .header(ContentType::TEXT_PLAIN)
            .body(mail.body.clone())
            .map_err(|_| MailError::Invalid)?;
        // A first connection without a message: when it fails, the server surely has no mail. The
        // SMTP library does not say at which step a send failed.
        let reachable = tokio::time::timeout(TIMEOUT, self.transport.test_connection()).await;
        if !matches!(reachable, Ok(Ok(true))) {
            return Err(MailError::Refused);
        }
        match tokio::time::timeout(TIMEOUT, self.transport.send(message)).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) if error.status().is_some() => Err(MailError::Refused),
            Ok(Err(_)) | Err(_) => Err(MailError::Unclear),
        }
    }
}

impl Mailer for SmtpMailer {
    fn send<'a>(
        &'a self,
        mail: &'a Mail,
    ) -> Pin<Box<dyn Future<Output = Result<(), MailError>> + Send + 'a>> {
        Box::pin(self.deliver(mail))
    }
}

/// A mail server for tests: it keeps what it got.
#[cfg(any(test, feature = "test-support"))]
#[allow(
    clippy::unwrap_used,
    reason = "test double: a poisoned lock must stop the test"
)]
pub mod fakes {
    use std::{future::Future, pin::Pin, sync::Mutex};

    use super::{Mail, MailError, Mailer};

    #[derive(Default)]
    pub struct FakeMailer {
        sent: Mutex<Vec<Mail>>,
        next: Mutex<Option<MailError>>,
    }

    impl FakeMailer {
        /// The mails that left, in order.
        pub fn sent(&self) -> Vec<Mail> {
            self.sent.lock().unwrap().clone()
        }

        /// The next send fails with `error` and keeps no mail.
        pub fn fail_next(&self, error: MailError) {
            *self.next.lock().unwrap() = Some(error);
        }
    }

    impl Mailer for FakeMailer {
        fn send<'a>(
            &'a self,
            mail: &'a Mail,
        ) -> Pin<Box<dyn Future<Output = Result<(), MailError>> + Send + 'a>> {
            Box::pin(async move {
                if let Some(error) = self.next.lock().unwrap().take() {
                    return Err(error);
                }
                self.sent.lock().unwrap().push(mail.clone());
                Ok(())
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use secrecy::SecretString;
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
        sync::mpsc,
    };

    use super::{Mail, MailError, Mailer, SmtpMailer, fakes::FakeMailer};

    /// What the fake server does after the end of the message.
    #[derive(Clone, Copy)]
    enum Answer {
        /// The final reply of the message.
        Reply(&'static str),
        /// Closes the connection without a reply: the server may have taken the mail.
        Drop,
        /// Never answers.
        Silent,
    }

    /// A small SMTP server on a free port. It returns its URL and the message lines it received.
    async fn server(greeting: &'static str, answer: Answer) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("smtp://{}", listener.local_addr().unwrap());
        let (lines_tx, lines_rx) = mpsc::channel(1_000);
        tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                let lines_tx = lines_tx.clone();
                tokio::spawn(async move {
                    let (read, mut write) = stream.into_split();
                    let mut lines = BufReader::new(read).lines();
                    write.write_all(greeting.as_bytes()).await.unwrap();
                    let mut in_data = false;
                    while let Ok(Some(line)) = lines.next_line().await {
                        if in_data {
                            if line == "." {
                                in_data = false;
                                match answer {
                                    Answer::Reply(reply) => {
                                        write.write_all(reply.as_bytes()).await.unwrap()
                                    }
                                    Answer::Drop => return,
                                    Answer::Silent => std::future::pending().await,
                                }
                            } else {
                                lines_tx.send(line).await.unwrap();
                            }
                            continue;
                        }
                        let reply: &str = match line.get(..4) {
                            Some("DATA") => {
                                in_data = true;
                                "354 go\r\n"
                            }
                            Some("QUIT") => "221 bye\r\n",
                            _ => "250 ok\r\n",
                        };
                        write.write_all(reply.as_bytes()).await.unwrap();
                    }
                });
            }
        });
        (url, lines_rx)
    }

    fn mail() -> Mail {
        Mail {
            to: "person@example.test".to_owned(),
            subject: "Confirm".to_owned(),
            body: "line one\nhttps://portal.example.test/register/confirm?token=abc".to_owned(),
        }
    }

    fn mailer(url: &str) -> SmtpMailer {
        SmtpMailer::new(
            &SecretString::from(url.to_owned()),
            "Aksara <no-reply@example.test>",
        )
        .unwrap()
    }

    #[tokio::test]
    async fn an_accepted_mail_leaves_as_plain_text() {
        let (url, mut lines) = server("220 hi\r\n", Answer::Reply("250 queued\r\n")).await;

        mailer(&url).send(&mail()).await.unwrap();

        let mut message = String::new();
        while let Ok(line) = lines.try_recv() {
            message.push_str(&line);
            message.push('\n');
        }
        assert!(message.contains("To: person@example.test"), "{message}");
        assert!(
            message.contains("Content-Type: text/plain; charset=utf-8"),
            "{message}"
        );
        assert!(message.contains("line one"), "{message}");
    }

    #[tokio::test]
    async fn a_reply_with_an_error_code_is_a_clear_refusal() {
        for reply in ["550 no such user\r\n", "451 try later\r\n"] {
            let (url, _lines) = server("220 hi\r\n", Answer::Reply(reply)).await;

            let result = mailer(&url).send(&mail()).await;

            assert!(
                matches!(result, Err(MailError::Refused)),
                "{reply}: {result:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_server_that_cannot_be_reached_refused_the_mail() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("smtp://{}", listener.local_addr().unwrap());
        drop(listener);

        let result = mailer(&url).send(&mail()).await;

        assert!(matches!(result, Err(MailError::Refused)), "{result:?}");
    }

    #[tokio::test]
    async fn a_lost_connection_after_the_message_is_unclear() {
        let (url, _lines) = server("220 hi\r\n", Answer::Drop).await;

        let result = mailer(&url).send(&mail()).await;

        assert!(matches!(result, Err(MailError::Unclear)), "{result:?}");
    }

    #[tokio::test]
    async fn a_silent_server_ends_after_five_seconds_as_unclear() {
        // C04
        let (url, _lines) = server("220 hi\r\n", Answer::Silent).await;
        let start = Instant::now();

        let result = mailer(&url).send(&mail()).await;

        assert!(matches!(result, Err(MailError::Unclear)), "{result:?}");
        assert!(
            start.elapsed() < Duration::from_secs(8),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn a_bad_url_or_sender_is_an_error_that_names_no_value() {
        // S03, S04: the URL can hold a password.
        let bad_url = SecretString::from("smtp://user:hunter2@[bad".to_owned());
        let good_url = SecretString::from("smtp://127.0.0.1:1025".to_owned());

        let url_error = SmtpMailer::new(&bad_url, "Aksara <a@example.test>")
            .err()
            .unwrap();
        let from_error = SmtpMailer::new(&good_url, "not an address").err().unwrap();

        assert!(!format!("{url_error:?}").contains("hunter2"));
        assert!(format!("{from_error}").contains("MAIL_FROM"));
    }

    #[tokio::test]
    async fn an_address_that_cannot_be_written_is_invalid_and_asks_no_server() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("smtp://{}", listener.local_addr().unwrap());
        let bad = Mail {
            to: "not an address".to_owned(),
            ..mail()
        };

        let result = mailer(&url).send(&bad).await;

        assert!(matches!(result, Err(MailError::Invalid)), "{result:?}");
    }

    #[test]
    fn debug_output_of_a_mail_shows_no_field() {
        // S03: the body holds a link with a token.
        assert_eq!(format!("{:?}", mail()), "Mail { *** }");
    }

    #[tokio::test]
    async fn the_fake_records_mail_and_answers_as_told() {
        let fake = FakeMailer::default();

        fake.send(&mail()).await.unwrap();
        fake.fail_next(MailError::Unclear);
        let failed = fake.send(&mail()).await;
        fake.send(&mail()).await.unwrap();

        assert!(matches!(failed, Err(MailError::Unclear)));
        assert_eq!(fake.sent().len(), 2);
        assert_eq!(fake.sent()[0].to, "person@example.test");
    }
}
