//! The composition root: the only crate that names every adapter. A library, so integration
//! tests can build the same wiring that `main` serves.

use std::sync::Arc;

use adapters::persistence::{
    CalculationStore, InMemoryCalculationRepository, InMemoryHistoryQueryRepository,
};
use adapters::web;
use application::command::CalculateCommandService;
use application::query::HistoryQueryService;
use axum::Router;

/// Both sides share one store; nothing else connects them.
pub fn compose() -> Router {
    let store = Arc::new(CalculationStore::default());
    let writes = Arc::new(InMemoryCalculationRepository::new(store.clone()));
    let reads = Arc::new(InMemoryHistoryQueryRepository::new(store));
    web::router(
        Arc::new(CalculateCommandService::new(writes)),
        Arc::new(HistoryQueryService::new(reads)),
    )
}
