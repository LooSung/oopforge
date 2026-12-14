use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CalculationId(Uuid);

impl CalculationId {
    /// Version 7, so IDs sort by creation time and keep a database index compact.
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }
}

impl FromStr for CalculationId {
    type Err = uuid::Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(raw).map(Self)
    }
}

impl fmt::Display for CalculationId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
