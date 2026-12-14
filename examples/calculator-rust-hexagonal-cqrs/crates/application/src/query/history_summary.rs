use std::time::SystemTime;

use domain::{Calculation, Operator};

/// Read model: a flat projection of one calculation, not a domain object.
#[derive(Debug, Clone, PartialEq)]
pub struct HistorySummary {
    pub calculation_id: String,
    pub operand_a: f64,
    pub operand_b: f64,
    pub operator: String,
    pub result: f64,
    pub performed_at: SystemTime,
}

impl From<&Calculation> for HistorySummary {
    fn from(calculation: &Calculation) -> Self {
        Self {
            calculation_id: calculation.id().to_string(),
            operand_a: calculation.operand_a(),
            operand_b: calculation.operand_b(),
            operator: lowercase_name(calculation.operator()).to_owned(),
            result: calculation.result(),
            performed_at: calculation.performed_at(),
        }
    }
}

fn lowercase_name(operator: Operator) -> &'static str {
    match operator {
        Operator::Add => "add",
        Operator::Subtract => "subtract",
        Operator::Multiply => "multiply",
        Operator::Divide => "divide",
    }
}
