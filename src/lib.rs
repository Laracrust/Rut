//! Tools to parse, validate, and generate Chilean RUTs in Laravel Rust.
//!
//! Parse, check, format, and generate RUTs with zero framework dependencies, or enable the
//! `validation` (default) and `database` (`full`) features for Laravel Rust validation rules,
//! `db::Embed` models, and `RutServiceProvider`.
//!
//! ```no_run
//! use laracrust_rut::prelude::*;
//!
//! let rut = Rut::parse("18.765.432-7")?;
//! assert!(rut.is_valid());
//! assert_eq!(rut.format_basic(), "18765432-7");
//!
//! let company = Generator::default().as_companies().make_one();
//! assert!(company.is_company());
//! # Ok::<(), RutError>(())
//! ```

pub mod error;
pub mod format;
pub mod generator;
pub mod globals;
pub mod rut;
pub mod static_rut;

#[cfg(feature = "validation")]
pub mod rules;

#[cfg(feature = "database")]
pub mod database;

#[cfg(any(feature = "validation", feature = "database"))]
pub mod config;

#[cfg(any(feature = "validation", feature = "database"))]
pub mod provider;

#[cfg(any(feature = "validation", feature = "database"))]
pub use config::RutConfig;
pub use error::RutError;
pub use format::RutFormat;
pub use generator::{Generator, GeneratorError};
#[cfg(any(feature = "validation", feature = "database"))]
pub use provider::RutServiceProvider;
#[cfg(all(feature = "validation", feature = "database"))]
pub use rules::{NumExists, NumUnique, RutExists, RutUnique};
#[cfg(feature = "validation")]
pub use rules::{StrictRut, ValidRut};
pub use rut::Rut;
pub use static_rut::StaticRut;

/// Common imports for working with Chilean RUTs across core, validation, database, and config APIs.
pub mod prelude {
    #[cfg(any(feature = "validation", feature = "database"))]
    pub use crate::config::RutConfig;
    #[cfg(feature = "database")]
    pub use crate::database::{
        is_company, is_contingency, is_investment_company, is_investor, is_permanent, is_person,
        is_temporal, rut_columns, rut_columns_nullable,
    };
    pub use crate::error::RutError;
    pub use crate::format::RutFormat;
    pub use crate::generator::{Generator, GeneratorError};
    #[cfg(any(feature = "validation", feature = "database"))]
    pub use crate::provider::RutServiceProvider;
    #[cfg(all(feature = "validation", feature = "database"))]
    pub use crate::rules::{NumExists, NumUnique, RutExists, RutUnique};
    #[cfg(feature = "validation")]
    pub use crate::rules::{StrictRut, ValidRut};
    pub use crate::rut::Rut;
    pub use crate::static_rut::StaticRut;
}
