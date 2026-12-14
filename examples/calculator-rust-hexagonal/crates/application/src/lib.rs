//! Ports are synchronous `Send + Sync` traits held as `Arc<dyn _>`: the in-memory adapters
//! never await, and an `async fn` in a trait is not dyn-compatible (probe P8 in
//! `docs/verification/rust-axum-stack-2026-12-14.md`).

pub mod integration;
pub mod provided;
pub mod required;
pub mod service;
