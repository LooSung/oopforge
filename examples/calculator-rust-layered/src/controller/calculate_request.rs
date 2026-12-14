use serde::Deserialize;
use utoipa::ToSchema;

use crate::domain::Operator;
use crate::service::CalculateCommand;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalculateRequest {
    pub(crate) operand_a: f64,
    pub(crate) operator: OperatorName,
    pub(crate) operand_b: f64,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum OperatorName {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl From<OperatorName> for Operator {
    fn from(name: OperatorName) -> Self {
        match name {
            OperatorName::Add => Self::Add,
            OperatorName::Subtract => Self::Subtract,
            OperatorName::Multiply => Self::Multiply,
            OperatorName::Divide => Self::Divide,
        }
    }
}

/// `-0.0 + 0.0` is `0.0`, so a negative zero operand is answered as `0.0`, as in the hexagonal
/// reference; `tests/request_contract.rs` pins it.
impl From<CalculateRequest> for CalculateCommand {
    fn from(request: CalculateRequest) -> Self {
        Self {
            operand_a: request.operand_a + 0.0,
            operator: request.operator.into(),
            operand_b: request.operand_b + 0.0,
        }
    }
}
