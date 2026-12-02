//! Error types for RUT parsing and validation.

/// Errors returned when parsing or validating a Chilean RUT.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RutError {
    /// The RUT number is outside `Rut::MIN..=Rut::MAX` or its verification digit does not match.
    #[error("The given RUT is invalid.")]
    Invalid,

    /// The input contains fewer than two valid `[0-9kK]` characters to split.
    #[error("The RUT needs at least 7 valid characters, {chars} given.")]
    Empty {
        /// Number of valid `[0-9kK]` characters found in the input.
        chars: usize,
    },
}
