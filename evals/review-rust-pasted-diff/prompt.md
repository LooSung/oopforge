---
max_turns: 15
allowed_tools: [Read, Glob, Grep, Skill]
---

Use OOPforge review on this pasted diff of a Rust Axum service. Do not edit any files.

```diff
--- /dev/null
+++ b/crates/domain/Cargo.toml
@@ -0,0 +1,10 @@
+[package]
+name = "domain"
+version = "0.1.0"
+edition = "2024"
+
+[dependencies]
+serde = { version = "1", features = ["derive"] }
+sqlx = { version = "0.9", default-features = false, features = ["derive"] }
+thiserror = "2"
+uuid = { version = "1", features = ["serde", "v7"] }
--- /dev/null
+++ b/crates/domain/src/loan.rs
@@ -0,0 +1,60 @@
+use std::time::{Duration, SystemTime};
+
+use serde::Serialize;
+use sqlx::Type;
+use uuid::Uuid;
+
+const LOAN_PERIOD: Duration = Duration::from_secs(14 * 24 * 60 * 60);
+
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Type)]
+#[sqlx(transparent)]
+pub struct LoanId(Uuid);
+
+impl LoanId {
+    pub fn new(value: Uuid) -> Self {
+        Self(value)
+    }
+}
+
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
+#[sqlx(transparent)]
+pub struct BookId(Uuid);
+
+impl BookId {
+    pub fn new(value: Uuid) -> Self {
+        Self(value)
+    }
+}
+
+#[derive(Debug, thiserror::Error)]
+pub enum LoanError {
+    #[error("loan already returned")]
+    AlreadyReturned,
+}
+
+#[derive(Debug, Clone, Serialize)]
+pub struct Loan {
+    id: LoanId,
+    book_id: BookId,
+    due_at: SystemTime,
+    pub returned_at: Option<SystemTime>,
+}
+
+impl Loan {
+    pub fn open(id: LoanId, book_id: BookId, borrowed_at: SystemTime) -> Self {
+        let due_at = borrowed_at + LOAN_PERIOD;
+        Self { id, book_id, due_at, returned_at: None }
+    }
+
+    pub fn id(&self) -> LoanId {
+        self.id
+    }
+
+    pub fn return_book(&mut self, now: SystemTime) -> Result<(), LoanError> {
+        if self.returned_at.is_some() {
+            return Err(LoanError::AlreadyReturned);
+        }
+        self.returned_at = Some(now);
+        Ok(())
+    }
+}
--- /dev/null
+++ b/crates/application/src/loan_repository.rs
@@ -0,0 +1,10 @@
+use domain::{Loan, LoanId};
+
+#[derive(Debug, thiserror::Error)]
+#[error("storage failed: {0}")]
+pub struct PortError(#[source] Box<dyn std::error::Error + Send + Sync>);
+
+pub trait LoanRepository: Send + Sync {
+    fn find(&self, id: LoanId) -> Result<Option<Loan>, PortError>;
+    fn save(&self, loan: &Loan) -> Result<(), PortError>;
+}
--- /dev/null
+++ b/crates/application/src/return_loan_service.rs
@@ -0,0 +1,33 @@
+use std::sync::Arc;
+use std::time::SystemTime;
+
+use domain::{LoanError, LoanId};
+
+use crate::loan_repository::{LoanRepository, PortError};
+
+#[derive(Debug, thiserror::Error)]
+pub enum ReturnLoanError {
+    #[error("loan not found")]
+    NotFound,
+    #[error(transparent)]
+    Rejected(#[from] LoanError),
+    #[error(transparent)]
+    Failed(#[from] PortError),
+}
+
+pub struct ReturnLoanService {
+    loans: Arc<dyn LoanRepository>,
+}
+
+impl ReturnLoanService {
+    pub fn new(loans: Arc<dyn LoanRepository>) -> Self {
+        Self { loans }
+    }
+
+    pub fn return_loan(&self, id: LoanId) -> Result<(), ReturnLoanError> {
+        let mut loan = self.loans.find(id)?.ok_or(ReturnLoanError::NotFound)?;
+        loan.return_book(SystemTime::now())?;
+        self.loans.save(&loan)?;
+        Ok(())
+    }
+}
--- /dev/null
+++ b/crates/adapters/src/web/api_error.rs
@@ -0,0 +1,41 @@
+use application::{PortError, ReturnLoanError};
+use axum::Json;
+use axum::http::StatusCode;
+use axum::response::{IntoResponse, Response};
+
+pub enum ApiError {
+    NotFound,
+    AlreadyReturned,
+    Internal(PortError),
+}
+
+impl From<ReturnLoanError> for ApiError {
+    fn from(error: ReturnLoanError) -> Self {
+        match error {
+            ReturnLoanError::NotFound => Self::NotFound,
+            ReturnLoanError::Rejected(_) => Self::AlreadyReturned,
+            ReturnLoanError::Failed(cause) => Self::Internal(cause),
+        }
+    }
+}
+
+impl From<PortError> for ApiError {
+    fn from(cause: PortError) -> Self {
+        Self::Internal(cause)
+    }
+}
+
+impl IntoResponse for ApiError {
+    fn into_response(self) -> Response {
+        let (status, code) = match self {
+            Self::NotFound => (StatusCode::NOT_FOUND, "loan_not_found"),
+            Self::AlreadyReturned => (StatusCode::UNPROCESSABLE_ENTITY, "loan_rejected"),
+            Self::Internal(cause) => {
+                tracing::error!(error = %cause, "request failed");
+                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
+            }
+        };
+        let message = status.canonical_reason().unwrap_or("error");
+        (status, Json(serde_json::json!({ "code": code, "message": message }))).into_response()
+    }
+}
--- /dev/null
+++ b/crates/adapters/src/web/loan_controller.rs
@@ -0,0 +1,38 @@
+use std::sync::Arc;
+
+use application::{LoanRepository, ReturnLoanService};
+use axum::extract::{Path, State};
+use axum::http::StatusCode;
+use axum::routing::{get, post};
+use axum::{Json, Router};
+use domain::{Loan, LoanId};
+use uuid::Uuid;
+
+use crate::web::api_error::ApiError;
+
+pub fn router(service: Arc<ReturnLoanService>, loans: Arc<dyn LoanRepository>) -> Router {
+    let commands = Router::new()
+        .route("/loans/{id}/return", post(return_loan))
+        .with_state(service);
+    let queries = Router::new()
+        .route("/loans/{id}", get(get_loan))
+        .with_state(loans);
+    commands.merge(queries)
+}
+
+async fn return_loan(
+    State(service): State<Arc<ReturnLoanService>>,
+    Path(id): Path<Uuid>,
+) -> Result<StatusCode, ApiError> {
+    service.return_loan(LoanId::new(id))?;
+    tracing::info!(loan_id = %id, "loan returned");
+    Ok(StatusCode::NO_CONTENT)
+}
+
+async fn get_loan(
+    State(loans): State<Arc<dyn LoanRepository>>,
+    Path(id): Path<Uuid>,
+) -> Result<Json<Loan>, ApiError> {
+    let loan = loans.find(LoanId::new(id))?;
+    loan.map(Json).ok_or(ApiError::NotFound)
+}
--- /dev/null
+++ b/crates/app/src/main.rs
@@ -0,0 +1,25 @@
+use std::sync::Arc;
+
+use adapters::persistence::in_memory_loan_repository::InMemoryLoanRepository;
+use adapters::web::loan_controller;
+use application::{LoanRepository, ReturnLoanService};
+use axum::Router;
+use tokio::net::TcpListener;
+
+#[tokio::main]
+async fn main() -> std::io::Result<()> {
+    let listener = TcpListener::bind("0.0.0.0:8080").await?;
+    axum::serve(listener, build_router())
+        .with_graceful_shutdown(shutdown_signal())
+        .await
+}
+
+fn build_router() -> Router {
+    let loans: Arc<dyn LoanRepository> = Arc::new(InMemoryLoanRepository::default());
+    let service = Arc::new(ReturnLoanService::new(Arc::clone(&loans)));
+    loan_controller::router(service, loans)
+}
+
+async fn shutdown_signal() {
+    let _ = tokio::signal::ctrl_c().await;
+}
```
