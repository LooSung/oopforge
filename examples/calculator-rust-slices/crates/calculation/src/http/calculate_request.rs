use domain::Operator;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CalculateRequest {
    operand_a: f64,
    operator: OperatorName,
    operand_b: f64,
}

impl CalculateRequest {
    /// `-0.0 + 0.0` is `0.0`, so a negative zero is answered as `0.0`, as in the other Rust
    /// references; `crates/server/tests/http.rs` pins it.
    pub(super) fn operands(&self) -> (f64, Operator, f64) {
        (
            self.operand_a + 0.0,
            self.operator.into(),
            self.operand_b + 0.0,
        )
    }
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "UPPERCASE")]
pub(super) enum OperatorName {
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
