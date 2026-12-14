//! The composition root: the only crate that names every adapter. A library, so integration
//! tests can build the same wiring that `main` serves.

use std::sync::Arc;

use adapters::audit::InMemoryAuditAdapter;
use adapters::messaging::{CalculationPerformedConsumer, OutboxRelay};
use adapters::persistence::InMemoryTransactionalAdapter;
use adapters::web;
use application::provided::Calculate;
use application::required::OutboxPort;
use application::service::{
    CalculateService, CalculationPerformedHandler, DomainEventHandler,
    SynchronousDomainEventDispatcher,
};
use axum::Router;
use domain::CalculationPerformed;

pub struct CalculatorApp {
    router: Router,
    store: Arc<InMemoryTransactionalAdapter>,
    relay: OutboxRelay,
    consumer: Arc<CalculationPerformedConsumer>,
    audit: Arc<InMemoryAuditAdapter>,
}

impl CalculatorApp {
    pub fn compose() -> Self {
        let store = Arc::new(InMemoryTransactionalAdapter::default());
        let consumer = Arc::new(CalculationPerformedConsumer::default());
        let audit = Arc::new(InMemoryAuditAdapter::default());
        Self {
            router: web::router(calculate(&store), Arc::clone(&audit)),
            relay: OutboxRelay::new(store.clone(), consumer.clone()),
            store,
            consumer,
            audit,
        }
    }

    pub fn router(&self) -> Router {
        self.router.clone()
    }

    pub fn outbox(&self) -> &dyn OutboxPort {
        self.store.as_ref()
    }

    pub fn relay(&self) -> &OutboxRelay {
        &self.relay
    }

    pub fn consumer(&self) -> &CalculationPerformedConsumer {
        &self.consumer
    }

    pub fn audit(&self) -> &InMemoryAuditAdapter {
        &self.audit
    }
}

fn calculate(store: &Arc<InMemoryTransactionalAdapter>) -> Arc<dyn Calculate> {
    let handler: Arc<dyn DomainEventHandler<CalculationPerformed>> =
        Arc::new(CalculationPerformedHandler::new(store.clone()));
    let dispatcher = Arc::new(SynchronousDomainEventDispatcher::new(vec![handler]));
    Arc::new(CalculateService::new(
        store.clone(),
        store.clone(),
        dispatcher,
    ))
}
