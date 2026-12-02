//! Core Chilean RUT value object and module-11 verification logic.

use std::fmt;
use std::str::FromStr;

use serde::de::{self, Deserializer, Visitor};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use crate::error::RutError;
use crate::format::RutFormat;
use crate::globals;

/// A Chilean RUT (Rol Unico Tributario), stored as its base number and verification digit.
///
/// `vd` stores a single-character `String` so it maps 1:1 to a database column when the `database`
/// feature is enabled. With that feature, [`laravel::db::Embed`] stores a `#[embed]` field across
/// `rut_num` and `rut_vd` and generates [`RutColumns`] for typed queries.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "database", derive(laravel::db::Embed))]
pub struct Rut {
    /// Base number without dots, hyphen, or verification digit, such as `18_765_432`.
    pub num: u32,
    /// Single-character verification digit (`"0"`..=`"9"`, `"K"`, or `"k"`).
    pub vd: String,
}

impl Rut {
    /// Minimum RUT number considered valid (`100_000`).
    pub const MIN: u32 = 100_000;
    /// Maximum RUT number considered valid (`200_000_000`).
    pub const MAX: u32 = 200_000_000;
    /// Lower bound separating personal RUTs from foreign investor RUTs (`46_000_000`).
    pub const INVESTOR_BASE: u32 = 46_000_000;
    /// Lower bound separating investor RUTs from investment company RUTs (`47_000_000`).
    pub const INVESTMENT_COMPANY_BASE: u32 = 47_000_000;
    /// Lower bound separating investment company RUTs from contingency RUTs (`48_000_000`).
    pub const CONTINGENCY_BASE: u32 = 48_000_000;
    /// Lower bound separating contingency RUTs from company RUTs (`60_000_000`).
    pub const COMPANY_BASE: u32 = 60_000_000;
    /// Lower bound separating permanent RUTs from temporal RUTs (`100_000_000`).
    pub const TEMPORAL_BASE: u32 = 100_000_000;

    /// Builds a [`Rut`] from `num` and `vd`, normalizing `vd` casing with [`globals::is_uppercase`].
    ///
    /// Does not check whether `num` is in [`Self::MIN`]..=[`Self::MAX`] or whether `vd` matches the
    /// module-11 check digit. Call [`Self::is_valid`] or [`Self::validate`] to verify.
    #[must_use]
    pub fn new(num: u32, vd: char) -> Self {
        let normalized = if globals::is_uppercase() {
            vd.to_ascii_uppercase()
        } else {
            vd.to_ascii_lowercase()
        };

        Self {
            num,
            vd: normalized.to_string(),
        }
    }

    /// Builds a [`Rut`] from `num` by computing its module-11 verification digit.
    ///
    /// For example, `Rut::from_num(18_765_432)` produces `"18.765.432-7"`. Uses
    /// [`Self::verify_digit_of`] to compute the digit and [`Self::new`] to apply casing.
    #[must_use]
    pub fn from_num(num: u32) -> Self {
        Self::new(num, Self::verify_digit_of(num))
    }

    /// Computes the uppercase module-11 verification digit (`'0'`..=`'9'` or `'K'`) for `num`.
    ///
    /// Multiplies decimal digits right-to-left by the repeating weights `2..=7`, sums the products,
    /// and maps `11 - (sum % 11)` with `11 -> '0'` and `10 -> 'K'`. For example,
    /// `Rut::verify_digit_of(18_765_432)` returns `'7'`.
    #[must_use]
    pub fn verify_digit_of(num: u32) -> char {
        let mut multiplier = 2_u32;
        let mut sum = 0_u32;
        let mut remaining = num;

        // Walk decimal digits right-to-left with weights cycling 2..=7.
        while remaining > 0 {
            if multiplier == 8 {
                multiplier = 2;
            }
            sum += (remaining % 10) * multiplier;
            remaining /= 10;
            multiplier += 1;
        }

        match 11 - (sum % 11) {
            11 => '0',
            10 => 'K',
            digit => char::from(b'0' + digit as u8),
        }
    }

    /// Strips every character outside `[0-9kK]` from `input` and splits the trailing verification digit.
    ///
    /// Returns `(num, vd)` with `vd` keeping its original letter case, such as `(48_250_863, '4')`
    /// for `"!4!@&8250863*-4!"`. Returns [`RutError::Empty`] when fewer than two valid characters
    /// remain, or [`RutError::Invalid`] when the numeric prefix cannot parse as `u32`.
    pub fn split(input: &str) -> Result<(u32, char), RutError> {
        // Retain only ASCII digits and K/k, matching PHP's `/[^\dkK]/` filter.
        let mut cleaned: String = input
            .chars()
            .filter(|ch| ch.is_ascii_digit() || matches!(ch, 'k' | 'K'))
            .collect();

        if cleaned.len() < 2 {
            return Err(RutError::Empty {
                chars: cleaned.len(),
            });
        }

        let vd = cleaned
            .pop()
            .expect("cleaned contains at least 2 ASCII characters");
        let num = cleaned.parse::<u32>().map_err(|_| RutError::Invalid)?;

        Ok((num, vd))
    }

    /// Parses a formatted or unformatted RUT string, such as `"18.765.432-7"`, into a [`Rut`].
    ///
    /// Delegates character filtering to [`Self::split`] and constructs the value with [`Self::new`].
    /// Does not reject out-of-range numbers or wrong verification digits; use [`Self::validate`] or
    /// [`Self::check`] when validity is required. Returns [`RutError::Empty`] or [`RutError::Invalid`]
    /// when `input` cannot be split.
    pub fn parse(input: &str) -> Result<Self, RutError> {
        let (num, vd) = Self::split(input)?;
        Ok(Self::new(num, vd))
    }

    /// Checks whether `input` splits cleanly, falls in [`Self::MIN`]..=[`Self::MAX`], and has the right verification digit.
    ///
    /// Never panics or returns an error; returns `false` on malformed, empty, or invalid input.
    #[must_use]
    pub fn check(input: &str) -> bool {
        let Ok((num, vd)) = Self::split(input) else {
            return false;
        };

        (Self::MIN..=Self::MAX).contains(&num)
            && vd.to_ascii_uppercase() == Self::verify_digit_of(num)
    }

    /// Returns whether `self.num` is in [`Self::MIN`]..=[`Self::MAX`] and `self.vd` matches its verification digit.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        if !(Self::MIN..=Self::MAX).contains(&self.num) {
            return false;
        }

        // Require exactly one character in `vd` so manually mutated multi-char strings fail.
        let mut chars = self.vd.chars();
        match (chars.next(), chars.next()) {
            (Some(vd), None) => vd.to_ascii_uppercase() == Self::verify_digit_of(self.num),
            _ => false,
        }
    }

    /// Returns whether [`Self::is_valid`] returns `false`.
    #[must_use]
    pub fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    /// Validates `self` and returns `Ok(self)` when valid.
    ///
    /// Returns [`RutError::Invalid`] when `self` fails [`Self::is_valid`].
    pub fn validate(&self) -> Result<&Self, RutError> {
        if self.is_valid() {
            Ok(self)
        } else {
            Err(RutError::Invalid)
        }
    }

    /// Returns whether `self` and `other` have the same `num` and `vd`.
    #[must_use]
    pub fn is_equal_to(&self, other: &Rut) -> bool {
        self == other
    }

    /// Returns whether `self` and `other` differ in `num` or `vd`.
    #[must_use]
    pub fn is_not_equal_to(&self, other: &Rut) -> bool {
        self != other
    }

    /// Returns whether `self.num` is below [`Self::INVESTOR_BASE`] (`46_000_000`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_person(&self) -> bool {
        self.num < Self::INVESTOR_BASE
    }

    /// Returns whether `self.num` is in `46_000_000..47_000_000` (`INVESTOR_BASE..INVESTMENT_COMPANY_BASE`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_investor(&self) -> bool {
        (Self::INVESTOR_BASE..Self::INVESTMENT_COMPANY_BASE).contains(&self.num)
    }

    /// Returns whether `self.num` is in `47_000_000..48_000_000` (`INVESTMENT_COMPANY_BASE..CONTINGENCY_BASE`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_investment_company(&self) -> bool {
        (Self::INVESTMENT_COMPANY_BASE..Self::CONTINGENCY_BASE).contains(&self.num)
    }

    /// Returns whether `self.num` is in `48_000_000..60_000_000` (`CONTINGENCY_BASE..COMPANY_BASE`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_contingency(&self) -> bool {
        (Self::CONTINGENCY_BASE..Self::COMPANY_BASE).contains(&self.num)
    }

    /// Returns whether `self.num` is in `60_000_000..100_000_000` (`COMPANY_BASE..TEMPORAL_BASE`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_company(&self) -> bool {
        (Self::COMPANY_BASE..Self::TEMPORAL_BASE).contains(&self.num)
    }

    /// Returns whether `self.num` is at or above [`Self::TEMPORAL_BASE`] (`100_000_000`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit. Unlike PHP's
    /// `RutScope::whereRutIsTemporal` (which has a quirk using `COMPANY_BASE` as lower bound)
    /// and PHP's `Rut::isTemporal` (which adds `< MAX`), this predicate is the exact complement
    /// of [`Self::is_permanent`].
    #[must_use]
    pub fn is_temporal(&self) -> bool {
        self.num >= Self::TEMPORAL_BASE
    }

    /// Returns whether `self.num` is below [`Self::TEMPORAL_BASE`] (`100_000_000`).
    ///
    /// Checks only `self.num` and does not require a valid verification digit.
    #[must_use]
    pub fn is_permanent(&self) -> bool {
        self.num < Self::TEMPORAL_BASE
    }

    /// Formats `self` using the current [`globals::default_format`].
    #[must_use]
    pub fn format(&self) -> String {
        self.format_with(globals::default_format())
    }

    /// Formats `self` using `format`.
    #[must_use]
    pub fn format_with(&self, format: RutFormat) -> String {
        format.format(self)
    }

    /// Formats `self` with [`RutFormat::Raw`], such as `"187654327"`.
    #[must_use]
    pub fn format_raw(&self) -> String {
        self.format_with(RutFormat::Raw)
    }

    /// Formats `self` with [`RutFormat::Basic`], such as `"18765432-7"`.
    #[must_use]
    pub fn format_basic(&self) -> String {
        self.format_with(RutFormat::Basic)
    }

    /// Formats `self` with [`RutFormat::Strict`], such as `"18.765.432-7"`.
    #[must_use]
    pub fn format_strict(&self) -> String {
        self.format_with(RutFormat::Strict)
    }
}

impl fmt::Display for Rut {
    /// Writes `self` formatted with [`Rut::format`] to `formatter`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format())
    }
}

impl FromStr for Rut {
    type Err = RutError;

    /// Parses `input` using [`Rut::parse`].
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl Serialize for Rut {
    /// Serializes `self` as a string using [`globals::json_format`], falling back to [`globals::default_format`].
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let format = globals::json_format().unwrap_or_else(globals::default_format);
        serializer.serialize_str(&self.format_with(format))
    }
}

impl<'de> Deserialize<'de> for Rut {
    /// Deserializes a [`Rut`] from a RUT string in any format or from a bare `u32` number.
    ///
    /// String inputs are parsed with [`Rut::parse`]. Non-negative integer inputs compute their
    /// verification digit with [`Rut::from_num`]. Fails on invalid strings, negative integers,
    /// integers above `u32::MAX`, or non-scalar values.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RutVisitor;

        impl Visitor<'_> for RutVisitor {
            type Value = Rut;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a RUT string or a non-negative integer")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Rut::parse(value).map_err(E::custom)
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let num = u32::try_from(value).map_err(|_| E::custom(RutError::Invalid))?;
                Ok(Rut::from_num(num))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let num = u32::try_from(value).map_err(|_| E::custom(RutError::Invalid))?;
                Ok(Rut::from_num(num))
            }
        }

        deserializer.deserialize_any(RutVisitor)
    }
}
