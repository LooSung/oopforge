use domain::Operator;
use serde::Deserialize;
use utoipa::ToSchema;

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
