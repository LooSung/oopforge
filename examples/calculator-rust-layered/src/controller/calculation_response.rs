use serde::Serialize;
use utoipa::ToSchema;

use crate::domain::Operator;
use crate::service::CalculationResult;

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalculationResponse {
    calculation_id: String,
    operand_a: f64,
    operator: &'static str,
    operand_b: f64,
    result: f64,
}

impl From<CalculationResult> for CalculationResponse {
    fn from(result: CalculationResult) -> Self {
        Self {
            calculation_id: result.calculation_id.to_string(),
            operand_a: result.operand_a,
            operator: lowercase_name(result.operator),
            operand_b: result.operand_b,
            result: result.result,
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
