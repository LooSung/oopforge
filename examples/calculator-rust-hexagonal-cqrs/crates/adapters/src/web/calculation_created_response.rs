use domain::CalculationId;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalculationCreatedResponse {
    calculation_id: String,
}

impl From<CalculationId> for CalculationCreatedResponse {
    fn from(id: CalculationId) -> Self {
        Self {
            calculation_id: id.to_string(),
        }
    }
}
