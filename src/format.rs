//! Formatting styles for Chilean RUT strings.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::rut::Rut;

/// Error returned when parsing a [`RutFormat`] from a string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Invalid RUT format `{0}`; expected strict, basic, or raw.")]
pub struct ParseRutFormatError(pub String);

/// A formatting style for rendering a [`Rut`] as a string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RutFormat {
    /// Dot thousands separators and a hyphen, such as `"18.765.432-7"`.
    #[default]
    Strict,
    /// A hyphen with no thousands separators, such as `"18765432-7"`.
    Basic,
    /// Digits and verification digit with no punctuation, such as `"187654327"`.
    Raw,
}

impl RutFormat {
    /// Formats `rut` in this style without modifying it.
    ///
    /// Returns strings such as `"18.765.432-7"` (`Strict`), `"18765432-7"` (`Basic`), or
    /// `"187654327"` (`Raw`).
    #[must_use]
    pub fn format(self, rut: &Rut) -> String {
        match self {
            Self::Strict => format_strict(rut),
            Self::Basic => format!("{}-{}", rut.num, rut.vd),
            Self::Raw => format!("{}{}", rut.num, rut.vd),
        }
    }
}

impl FromStr for RutFormat {
    type Err = ParseRutFormatError;

    /// Parses `"strict"`, `"basic"`, or `"raw"` in any ASCII letter case.
    ///
    /// Returns [`ParseRutFormatError`] when `value` does not match a known format name.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.eq_ignore_ascii_case("strict") {
            Ok(Self::Strict)
        } else if value.eq_ignore_ascii_case("basic") {
            Ok(Self::Basic)
        } else if value.eq_ignore_ascii_case("raw") {
            Ok(Self::Raw)
        } else {
            Err(ParseRutFormatError(value.to_owned()))
        }
    }
}

/// Inserts dot thousands separators into `rut.num` and appends `"-{vd}"`.
fn format_strict(rut: &Rut) -> String {
    let digits = rut.num.to_string();
    let dot_count = (digits.len() - 1) / 3;
    let mut output = String::with_capacity(digits.len() + dot_count + 1 + rut.vd.len());

    // Emit the leading 1..=3 digits, then prepend '.' before each remaining 3-digit group.
    let leading_len = match digits.len() % 3 {
        0 => 3,
        remainder => remainder,
    };
    output.push_str(&digits[..leading_len]);

    for group in digits.as_bytes()[leading_len..].chunks(3) {
        output.push('.');
        // `digits` comes from `u32::to_string`, so every byte is valid ASCII.
        output.push_str(std::str::from_utf8(group).expect("u32 decimal digits are ASCII"));
    }

    output.push('-');
    output.push_str(&rut.vd);
    output
}
