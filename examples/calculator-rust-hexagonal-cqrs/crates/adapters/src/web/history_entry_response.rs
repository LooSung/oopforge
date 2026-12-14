use std::time::SystemTime;

use application::query::HistorySummary;
use jiff::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use super::api_error::ApiError;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryEntryResponse {
    calculation_id: String,
    operand_a: f64,
    operand_b: f64,
    operator: String,
    result: f64,
    #[schema(format = DateTime)]
    performed_at: String,
}

impl TryFrom<HistorySummary> for HistoryEntryResponse {
    type Error = ApiError;

    fn try_from(summary: HistorySummary) -> Result<Self, ApiError> {
        Ok(Self {
            calculation_id: summary.calculation_id,
            operand_a: summary.operand_a,
            operand_b: summary.operand_b,
            operator: summary.operator,
            result: summary.result,
            performed_at: utc_millis(summary.performed_at)?,
        })
    }
}

/// UTC with a `Z`, as Java's `Instant` reads, always with three fraction digits.
fn utc_millis(at: SystemTime) -> Result<String, jiff::Error> {
    Timestamp::try_from(at).map(|timestamp| format!("{timestamp:.3}"))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::utc_millis;

    #[test]
    fn prints_utc_with_three_fraction_digits() {
        let cases = [
            (0, "2026-12-14T08:00:00.000Z"),
            (120_000_000, "2026-12-14T08:00:00.120Z"),
            (999_999_999, "2026-12-14T08:00:00.999Z"),
        ];
        for (nanos, expected) in cases {
            let at = UNIX_EPOCH + Duration::new(1_797_235_200, nanos);
            assert_eq!(utc_millis(at).unwrap(), expected);
        }
    }
}
