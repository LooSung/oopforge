#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::num::NonZeroUsize;
use std::sync::Arc;

use adapters::persistence::{
    CalculationStore, InMemoryCalculationRepository, InMemoryHistoryQueryRepository,
};
use application::command::{Calculate, CalculateCommand, CalculateCommandService};
use application::query::{CalculationHistory, HistoryQueryService};
use domain::Operator;

#[test]
fn lists_history_most_recent_first_after_commands() {
    let store = Arc::new(CalculationStore::default());
    let writes = Arc::new(InMemoryCalculationRepository::new(store.clone()));
    let command = CalculateCommandService::new(writes);
    let query = HistoryQueryService::new(Arc::new(InMemoryHistoryQueryRepository::new(store)));

    perform(&command, 1.0, Operator::Add, 2.0);
    perform(&command, 5.0, Operator::Multiply, 3.0);

    let history = query.list_recent(NonZeroUsize::new(10).unwrap()).unwrap();

    let results: Vec<f64> = history.iter().map(|summary| summary.result).collect();
    assert_eq!(results, [15.0, 3.0]);
}

fn perform(command: &dyn Calculate, operand_a: f64, operator: Operator, operand_b: f64) {
    command
        .handle(CalculateCommand {
            operand_a,
            operator,
            operand_b,
        })
        .unwrap();
}
