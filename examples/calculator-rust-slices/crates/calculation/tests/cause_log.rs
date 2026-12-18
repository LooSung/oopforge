#![allow(
    clippy::unwrap_used,
    reason = "test helpers; a failure here fails the test that called it"
)]

//! A failing statement leaves its cause in the log at `error`; the error value carries none.

use std::io;
use std::sync::{Arc, Mutex};

use calculation::{CalculationError, CalculationService};
use domain::Operator;
use store::Db;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_failing_statement_logs_its_cause_at_error() {
    let logs = Captured::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let _scope = tracing::subscriber::set_default(subscriber);
    let unprepared = CalculationService::new(Db::connect("sqlite::memory:").await.unwrap());

    let failed = unprepared.calculate(1.0, Operator::Add, 2.0).await;

    assert_eq!(failed.unwrap_err(), CalculationError::Failed);
    let text = String::from_utf8_lossy(&logs.0.lock().unwrap()).into_owned();
    assert!(
        text.contains("ERROR") && text.contains("no such table"),
        "{text}"
    );
}
