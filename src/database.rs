//! Database integration for the `Rut` value object: migration columns, category conditions, and
//! native filtering on an embedded `Rut`.
//!
//! A model field marked `#[embed]` stores a [`Rut`] across two columns, `rut_num` and `rut_vd`.
//! Queries filter the whole value or each column directly, which replaces the PHP `whereRut`,
//! `whereRutIn`, and `findRut` builder macros with native typed-column conditions:
//!
//! ```no_run
//! # use laracrust_rut::Rut;
//! # use laravel::model::model;
//! # #[model]
//! # pub struct User {
//! #     pub id: i64,
//! #     pub name: String,
//! #     #[embed]
//! #     pub rut: Rut,
//! # }
//! # async fn example() -> laravel::Result<()> {
//! let rut = Rut::parse("20.490.006-K")?;
//!
//! // The whole RUT, number and verification digit together.
//! let same = User::query().filter(User::rut.eq(&rut)).get().await?;
//!
//! // Only the number, as the PHP `whereRut` macro did.
//! let one = User::query().filter(User::rut.num.eq(rut.num)).get().await?;
//!
//! // Several numbers at once, as the PHP `whereRutIn` macro did.
//! let some = User::query().filter(User::rut.num.is_in([rut.num, 6_123_400])).get().await?;
//!
//! // The first row holding the RUT, as the PHP `findRut` macro did.
//! let found = User::first_where(User::rut.eq(&rut)).await?;
//! # let _ = (same, one, some, found);
//! # Ok(()) }
//! ```
//!
//! The category helpers below build the conditions the PHP `RutScope` macros (`whereRutIsPerson`,
//! `whereRutIsCompany`, ...) built on the number column:
//!
//! ```no_run
//! # use laracrust_rut::{database, Rut};
//! # use laravel::model::model;
//! # #[model]
//! # pub struct User {
//! #     pub id: i64,
//! #     pub name: String,
//! #     #[embed]
//! #     pub rut: Rut,
//! # }
//! # async fn example() -> laravel::Result<()> {
//! let companies = User::query()
//!     .filter(database::is_company(User::rut.num))
//!     .get()
//!     .await?;
//! # Ok(()) }
//! ```
//!
//! Migrations create the two columns with [`rut_columns`]:
//!
//! ```no_run
//! # async fn example() -> laravel::Result<()> {
//! use laravel::db;
//!
//! db::default_connection()?.schema().create("users", |table| {
//!     table.id();
//!     table.string("name");
//!     laracrust_rut::database::rut_columns(table, "rut");
//! })
//! .await?;
//! # Ok(()) }
//! ```

use laravel::db::Condition;
use laravel::db::schema::Blueprint;
use laravel::model::Column;

use crate::Rut;

/// Builds a condition matching natural-person RUTs (below `46_000_000`).
///
/// Pass the embedded number column, such as `is_person(User::rut.num)`. Matches the same range as
/// [`Rut::is_person`](crate::Rut::is_person).
#[must_use]
pub fn is_person<M>(num: Column<M, u32>) -> Condition {
    num.lt(Rut::INVESTOR_BASE)
}

/// Builds a condition matching foreign-investor RUTs (`46_000_000..47_000_000`).
///
/// Pass the embedded number column, such as `is_investor(User::rut.num)`. Matches the same range
/// as [`Rut::is_investor`](crate::Rut::is_investor).
#[must_use]
pub fn is_investor<M>(num: Column<M, u32>) -> Condition {
    num.ge(Rut::INVESTOR_BASE) & num.lt(Rut::INVESTMENT_COMPANY_BASE)
}

/// Builds a condition matching investment-company RUTs (`47_000_000..48_000_000`).
///
/// Pass the embedded number column, such as `is_investment_company(User::rut.num)`. Matches the
/// same range as [`Rut::is_investment_company`](crate::Rut::is_investment_company).
#[must_use]
pub fn is_investment_company<M>(num: Column<M, u32>) -> Condition {
    num.ge(Rut::INVESTMENT_COMPANY_BASE) & num.lt(Rut::CONTINGENCY_BASE)
}

/// Builds a condition matching contingency RUTs (`48_000_000..60_000_000`).
///
/// Pass the embedded number column, such as `is_contingency(User::rut.num)`. Matches the same
/// range as [`Rut::is_contingency`](crate::Rut::is_contingency).
#[must_use]
pub fn is_contingency<M>(num: Column<M, u32>) -> Condition {
    num.ge(Rut::CONTINGENCY_BASE) & num.lt(Rut::COMPANY_BASE)
}

/// Builds a condition matching company RUTs (`60_000_000..100_000_000`).
///
/// Pass the embedded number column, such as `is_company(User::rut.num)`. Matches the same range as
/// [`Rut::is_company`](crate::Rut::is_company).
#[must_use]
pub fn is_company<M>(num: Column<M, u32>) -> Condition {
    num.ge(Rut::COMPANY_BASE) & num.lt(Rut::TEMPORAL_BASE)
}

/// Builds a condition matching temporal RUTs (at or above `100_000_000`).
///
/// Pass the embedded number column, such as `is_temporal(User::rut.num)`. Matches the same range
/// as [`Rut::is_temporal`](crate::Rut::is_temporal). Unlike PHP's `whereRutIsTemporal` quirk
/// (which uses `COMPANY_BASE`), this starts at [`Rut::TEMPORAL_BASE`].
#[must_use]
pub fn is_temporal<M>(num: Column<M, u32>) -> Condition {
    num.ge(Rut::TEMPORAL_BASE)
}

/// Builds a condition matching permanent RUTs (below `100_000_000`).
///
/// Pass the embedded number column, such as `is_permanent(User::rut.num)`. Matches the same range
/// as [`Rut::is_permanent`](crate::Rut::is_permanent) and is the exact complement of
/// [`is_temporal`].
#[must_use]
pub fn is_permanent<M>(num: Column<M, u32>) -> Condition {
    num.lt(Rut::TEMPORAL_BASE)
}

/// Adds the two columns an embedded [`Rut`] needs to the table: `{prefix}_num` and `{prefix}_vd`.
///
/// The number column is an unsigned 32-bit integer, and the verification digit column is one fixed
/// character. Call it inside a migration for every `#[embed]` field, using the field name as the
/// `prefix` the embed uses by default:
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// use laravel::db;
///
/// db::default_connection()?.schema().create("users", |table| {
///     table.id();
///     table.string("name");
///     laracrust_rut::database::rut_columns(table, "rut");
/// })
/// .await?;
/// # Ok(()) }
/// ```
pub fn rut_columns(table: &mut Blueprint, prefix: &str) {
    columns(table, prefix, false);
}

/// Adds the two columns of [`rut_columns`], each nullable.
///
/// Use it for tables whose rows may have no RUT yet, such as tables shared with rows the rules
/// of the `validation` feature check without a model.
pub fn rut_columns_nullable(table: &mut Blueprint, prefix: &str) {
    columns(table, prefix, true);
}

/// Adds the `{prefix}_num` unsigned integer column and the `{prefix}_vd` one-character column,
/// both nullable when `nullable` is `true`.
fn columns(table: &mut Blueprint, prefix: &str, nullable: bool) {
    let num = table.integer(format!("{prefix}_num")).unsigned();

    if nullable {
        num.nullable();
    }

    // The number column borrow ends here, so the digit column can borrow the table next.
    let vd = table.char(format!("{prefix}_vd")).length(1);

    if nullable {
        vd.nullable();
    }
}
