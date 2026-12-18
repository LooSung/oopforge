use domain::{Calculation, Operator};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CalculationResponse {
    calculation_id: String,
    operand_a: f64,
    operator: &'static str,
    operand_b: f64,
    result: f64,
}

impl From<Calculation> for CalculationResponse {
    fn from(calculation: Calculation) -> Self {
        Self {
            calculation_id: calculation.id().to_string(),
            operand_a: calculation.operand_a(),
            operator: lowercase_name(calculation.operator()),
            operand_b: calculation.operand_b(),
            result: calculation.result(),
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
