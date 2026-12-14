use std::sync::Arc;

use adapters::persistence::{
    CalculationStore, InMemoryCalculationRepository, InMemoryHistoryQueryRepository,
};
use application::command::{Calculate, CalculateCommand, CalculateCommandService};
use application::query::HistoryQueryRepository;
use domain::{CalculationId, Operator};

#[test]
fn returns_id_not_read_model() {
    let store = Arc::new(CalculationStore::default());
    let writes = Arc::new(InMemoryCalculationRepository::new(store.clone()));
    let service = CalculateCommandService::new(writes);

    let id: CalculationId = service
        .handle(CalculateCommand {
            operand_a: 10.0,
            operator: Operator::Add,
            operand_b: 5.0,
        })
        .unwrap();

    let reads = InMemoryHistoryQueryRepository::new(store);
    assert!(reads.find_by_id(id).unwrap().is_some());
}
