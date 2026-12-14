use application::provided::CalculateCommand;
use domain::Operator;

use super::calculate_request::CalculateRequest;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NormalizedRequest {
    operand_a: f64,
    operator: Operator,
    operand_b: f64,
}

impl NormalizedRequest {
    pub(crate) fn command(self) -> CalculateCommand {
        CalculateCommand {
            operand_a: self.operand_a,
            operator: self.operator,
            operand_b: self.operand_b,
        }
    }
}

/// `-0.0 + 0.0` is `0.0`: Kotlin answers negative zero as `0.0`, and a replay must treat the
/// two as the same request.
impl From<CalculateRequest> for NormalizedRequest {
    fn from(request: CalculateRequest) -> Self {
        Self {
            operand_a: request.operand_a + 0.0,
            operator: request.operator.into(),
            operand_b: request.operand_b + 0.0,
        }
    }
}
