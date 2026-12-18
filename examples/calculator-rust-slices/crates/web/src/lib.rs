//! HTTP pieces every feature shares: the error body, the request extractors, and the panic
//! answer. No feature's routes live here.

mod api_error;
mod json_object;
mod panic;
mod parsed_path;

pub use api_error::{ApiError, ApiErrorBody};
pub use json_object::JsonObject;
pub use panic::catch_panics;
pub use parsed_path::ParsedPath;
