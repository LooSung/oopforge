use std::sync::Arc;

use application::service::CalculateService;

use super::api_error::ApiError;
use super::calculate_request::CalculateRequest;
use super::calculation_response::CalculationResponse;
use super::idempotency_key::IdempotencyKey;
use super::idempotency_store::IdempotencyStore;
use super::normalized_request::NormalizedRequest;

pub(crate) struct IdempotentCalculationHandler {
    calculate: Arc<CalculateService>,
    idempotency_store: IdempotencyStore,
}

impl IdempotentCalculationHandler {
    pub(crate) fn new(calculate: Arc<CalculateService>) -> Self {
        Self {
            calculate,
            idempotency_store: IdempotencyStore::default(),
        }
    }

    pub(crate) fn handle(
        &self,
        request: CalculateRequest,
        idempotency_key: Option<IdempotencyKey>,
    ) -> Result<CalculationResponse, ApiError> {
        let normalized = NormalizedRequest::from(request);
        let perform = || self.perform(normalized);
        self.idempotency_store
            .execute(idempotency_key, normalized, perform)
    }

    fn perform(&self, request: NormalizedRequest) -> Result<CalculationResponse, ApiError> {
        let result = self.calculate.handle(request.command())?;
        Ok(CalculationResponse::from(result))
    }
}
