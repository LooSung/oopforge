use std::error::Error;
use std::fmt;
use std::str::FromStr;

/// A UUID's 128 bits. The domain only parses and prints it; the feature that creates a
/// calculation mints it, so the domain needs no `uuid` crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CalculationId(u128);

impl From<u128> for CalculationId {
    fn from(bits: u128) -> Self {
        Self(bits)
    }
}

impl fmt::Display for CalculationId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = format!("{:032x}", self.0);
        let groups = [
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..],
        ];
        formatter.write_str(&groups.join("-"))
    }
}

/// Only the hyphenated form, in either case: `8-4-4-4-12` hex digits.
impl FromStr for CalculationId {
    type Err = ParseCalculationIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hyphens_in_place = [8, 13, 18, 23]
            .iter()
            .all(|&index| text.as_bytes().get(index) == Some(&b'-'));
        let digits: String = text.chars().filter(|&c| c != '-').collect();
        let well_formed = text.len() == 36
            && hyphens_in_place
            && digits.len() == 32
            && digits.chars().all(|c| c.is_ascii_hexdigit());
        if !well_formed {
            return Err(ParseCalculationIdError);
        }
        u128::from_str_radix(&digits, 16)
            .map(Self)
            .map_err(|_| ParseCalculationIdError)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseCalculationIdError;

impl fmt::Display for ParseCalculationIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a hyphenated UUID")
    }
}

impl Error for ParseCalculationIdError {}
