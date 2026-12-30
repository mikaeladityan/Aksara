//! The panic hook is global, so it has its own test process.

use std::{
    io::Write,
    panic::catch_unwind,
    sync::{Arc, Mutex},
};

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut out) = self.0.lock() {
            out.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_panic_is_logged_with_its_place_and_without_its_message() {
    let sink = Sink::default();
    let writer = sink.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .finish();
    platform::config::install_panic_hook();

    tracing::subscriber::with_default(subscriber, || {
        let secret = "budi@example.com";
        assert!(catch_unwind(|| panic!("no participant {secret}")).is_err());
    });

    let log = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("panic_hook.rs"), "{log}");
    assert!(log.contains("\"level\":\"ERROR\""), "{log}");
    assert!(!log.contains("budi@example.com"), "{log}");
}
