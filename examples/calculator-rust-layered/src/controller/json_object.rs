use axum::Json;
use axum::extract::FromRequest;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::api_error::ApiError;

/// Read as an object first: a serde struct also deserializes from a JSON array, which the
/// contract rejects. A map also keeps the last of two duplicate keys, as Jackson does.
#[derive(Deserialize, FromRequest)]
#[serde(transparent)]
#[from_request(via(Json), rejection(ApiError))]
pub(crate) struct JsonObject(Map<String, Value>);

impl JsonObject {
    pub(crate) fn decode<T: DeserializeOwned>(self) -> Result<T, ApiError> {
        serde_json::from_value(Value::Object(self.0)).map_err(|_| ApiError::InvalidRequest)
    }
}
