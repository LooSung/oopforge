use domain::Register;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AdditionRequest {
    pub(super) calculation_id: String,
}

/// `value` is `null` while the register is empty.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct MemoryResponse {
    value: Option<f64>,
}

impl From<Register> for MemoryResponse {
    fn from(register: Register) -> Self {
        Self {
            value: register.value(),
        }
    }
}
