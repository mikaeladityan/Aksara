//! Serves HTTP until the stop signal, and never longer than a limit after it (C06).

use std::{net::SocketAddr, time::Duration};

use axum::Router;
use tokio::{net::TcpListener, sync::oneshot};

/// Stops accepting at `signal` and lets running requests finish. axum waits for every open
/// connection, so one client that sent half a request would hold a deploy. After `limit`, the rest is cut.
pub async fn serve(
    listener: TcpListener,
    app: Router,
    signal: impl Future<Output = ()> + Send + 'static,
    limit: Duration,
) -> std::io::Result<()> {
    let (stopping, stopped) = oneshot::channel();
    // Connect info gives the login limit the socket address when no trusted client IP arrives.
    let service = app.into_make_service_with_connect_info::<SocketAddr>();
    let server = axum::serve(listener, service).with_graceful_shutdown(async move {
        signal.await;
        // The receiver lives as long as this server.
        let _ = stopping.send(());
    });
    tokio::select! {
        result = async { server.await } => result,
        () = async {
            // An error means that the server ended first: then the other branch returns.
            if stopped.await.is_err() {
                std::future::pending::<()>().await;
            }
            tokio::time::sleep(limit).await;
        } => {
            tracing::warn!(?limit, "connections still open at the stop limit, closing them");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use axum::{Router, routing::get};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
        sync::oneshot,
    };

    use super::serve;

    #[tokio::test]
    async fn a_half_sent_request_cannot_hold_the_stop() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, signal) = oneshot::channel::<()>();
        let server = tokio::spawn(serve(
            listener,
            Router::new(),
            async {
                let _ = signal.await;
            },
            Duration::from_millis(300),
        ));
        let mut client = TcpStream::connect(addr).await.unwrap();
        client.write_all(b"GET / HTTP/1.1\r\nHost:").await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;

        let started = Instant::now();
        stop.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .expect("the server must stop")
            .unwrap()
            .unwrap();

        assert!(started.elapsed() >= Duration::from_millis(300));
    }

    #[tokio::test]
    async fn a_running_request_finishes_before_the_stop() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, signal) = oneshot::channel::<()>();
        let slow = get(|| async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            "done"
        });
        let server = tokio::spawn(serve(
            listener,
            Router::new().route("/", slow),
            async {
                let _ = signal.await;
            },
            Duration::from_secs(5),
        ));
        let mut client = TcpStream::connect(addr).await.unwrap();
        client
            .write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;

        let started = Instant::now();
        stop.send(()).unwrap();
        let mut answer = String::new();
        client.read_to_string(&mut answer).await.unwrap();
        server.await.unwrap().unwrap();

        assert!(answer.ends_with("done"), "{answer}");
        assert!(
            started.elapsed() < Duration::from_secs(4),
            "it does not wait for the limit"
        );
    }
}
