//! The composition root: the only place that names both the controller and a repository.
//! A library, so integration tests can build the same wiring that `main` serves.

use std::sync::Arc;

use axum::Router;

pub mod controller;
pub mod domain;
pub mod repository;
pub mod service;

use repository::InMemoryCalculationRepository;
use service::CalculatorService;

pub fn app() -> Router {
    let repository = Arc::new(InMemoryCalculationRepository::default());
    controller::router(Arc::new(CalculatorService::new(repository)))
}
