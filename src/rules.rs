//! Validation rules that check Chilean RUT input against parsing, casing, and the database.
//!
//! Each rule is a [`ValidationRule`], so it works as any expression inside `#[validate(..)]` on
//! an input struct. Rules are non-implicit: the framework skips them on missing, blank, and null
//! values, so pair them with `required` when the field must be present.

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::globals;
use crate::rut::Rut;

/// Message shown when the field does not hold a valid RUT, as in the PHP package's validation language file.
const INVALID_MESSAGE: &str = "The :attribute must be a valid RUT.";

/// Message shown when the field holds a valid RUT that is not written in strict format.
const STRICT_MESSAGE: &str = "The :attribute must be a properly formatted RUT.";

/// Message shown when the field's RUT is not in the database table the rule checks.
#[cfg(feature = "database")]
const NOT_FOUND_MESSAGE: &str = "The selected :attribute is invalid.";

/// Message shown when the field's RUT is already present in the table the rule checks.
#[cfg(feature = "database")]
const TAKEN_MESSAGE: &str = "The :attribute has already been taken.";

/// Parses the field's submitted value into a [`Rut`], accepting text and JSON numbers.
///
/// PHP's `Rut::parse` casts numbers to strings before splitting, so a JSON number submission
/// behaves the same here. Returns `None` for values a RUT cannot hold, such as booleans, arrays,
/// or files, and for strings [`Rut::parse`] cannot split.
fn submitted_rut(field: &Field<'_>) -> Option<Rut> {
    match field.value? {
        InputValue::String(text) => Rut::parse(text).ok(),
        InputValue::Number(number) => Rut::parse(&number.to_string()).ok(),
        _ => None,
    }
}

/// Returns the field's [`Rut`] when it parses, has a correct verification digit, and is not a
/// blacklisted dummy while the blacklist is enabled, like the PHP `ValidatesRut::parse()` helper.
///
/// Returns `None` on any failed check, so callers reject without touching the database.
fn checked_rut(field: &Field<'_>) -> Option<Rut> {
    let rut = submitted_rut(field)?;

    if globals::is_blacklisted(rut.num) || rut.is_invalid() {
        None
    } else {
        Some(rut)
    }
}

/// Requires the field to hold a valid RUT, rejecting blacklisted dummies when enabled.
///
/// A RUT is valid when it parses, its number falls in [`Rut::MIN`]..=[`Rut::MAX`], and its
/// module-11 verification digit matches. Accepts formatted or unformatted text such as
/// `"12.345.678-5"` or `"123456785"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValidRut;

impl ValidationRule for ValidRut {
    /// Rejects the field when its value does not parse into a valid, non-blacklisted RUT.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if checked_rut(field).is_some() {
            Ok(())
        } else {
            Err(field.reject(INVALID_MESSAGE))
        }
    }
}

/// Requires the field to hold a valid RUT written in exact strict format.
///
/// The raw text submission must equal [`Rut::format_strict`] of the parsed RUT, so
/// `"12.345.678-5"` passes while `"123456785"` and dirty strings fail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StrictRut;

impl ValidationRule for StrictRut {
    /// Rejects the field when the raw submission differs from the parsed RUT's strict format, or
    /// when the RUT is invalid or blacklisted while the blacklist is enabled.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // Only a text submission can equal a strict-format string, mirroring PHP where the strict
        // comparison against the original mixed value fails for every non-string.
        let matches = field.value.and_then(InputValue::as_str).is_some_and(|raw| {
            Rut::parse(raw).is_ok_and(|rut| {
                !globals::is_blacklisted(rut.num) && rut.is_valid() && rut.format_strict() == raw
            })
        });

        if matches {
            Ok(())
        } else {
            Err(field.reject(STRICT_MESSAGE))
        }
    }
}

/// Whether `identifier` is a table or column path: at most two dot-separated parts, each starting
/// with an ASCII letter or underscore and continuing with ASCII alphanumerics or underscores.
///
/// The framework keeps this check and its driver-aware quoting internal to `laravel::db`, so this
/// rule ports both inline, character for character. An identifier that passes the check cannot
/// contain quote characters, which is what makes interpolating it into the rule's SQL fragment safe.
#[cfg(feature = "database")]
fn is_identifier_path(identifier: &str) -> bool {
    let is_part = |part: &str| {
        part.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_')
            && part
                .chars()
                .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
    };

    identifier.split('.').count() <= 2 && identifier.split('.').all(is_part)
}

/// Quotes a dot-separated identifier for `driver`, so it can never become SQL syntax.
///
/// The framework quotes with backticks on SQLite, MySQL, and MariaDB, because SQLite reads a
/// double-quoted name it can't resolve as a string literal, and with double quotes on PostgreSQL.
#[cfg(feature = "database")]
fn quote_identifier(driver: laravel::db::Driver, identifier: &str) -> String {
    let quote = match driver {
        laravel::db::Driver::MySql | laravel::db::Driver::MariaDb | laravel::db::Driver::Sqlite => {
            '`'
        }
        laravel::db::Driver::Postgres => '"',
    };

    identifier
        .split('.')
        .map(|part| format!("{quote}{part}{quote}"))
        .collect::<Vec<_>>()
        .join(".")
}

/// Runs the PHP `ValidatesRut::query()` port: whether a row of `table` holds the RUT.
///
/// The query is `WHERE {num_column} = ?` and, when `vd_column` is given, `WHERE UPPER({vd_column})
/// = ?` with the uppercased bind, plus `WHERE {id_column} != ?` when a row is ignored. Only the
/// default connection is queried, like the built-in database rules.
///
/// Fails when an identifier is not a valid table or column path, or when the query fails.
#[cfg(feature = "database")]
async fn rut_row_exists(
    table: &str,
    num_column: &str,
    vd_column: Option<&str>,
    ignored: Option<(&str, i64)>,
    rut: &Rut,
) -> laravel::Result<bool> {
    // Validate every identifier before any SQL runs, so a bad rule configuration fails loudly
    // instead of being quoted into the query.
    for identifier in [
        Some(table),
        Some(num_column),
        vd_column,
        ignored.map(|(id, _)| id),
    ]
    .into_iter()
    .flatten()
    {
        if !is_identifier_path(identifier) {
            return Err(laravel::Error::msg(format!(
                "`{identifier}` isn't a table or column name for a database validation rule"
            )));
        }
    }

    let connection = laravel::db::default_connection()?;
    let driver = connection.driver();

    // Wrap the verification-digit column in `upper()`, which every driver exposes, so rows
    // written with either case match the uppercased bind, as PHP's `whereRaw("UPPER(...)")` does.
    let condition = match vd_column {
        Some(vd_column) => {
            let upper_column =
                laravel::db::expr(laravel::db::raw!(laravel::db::sqlx::AssertSqlSafe(
                    format!("upper({})", quote_identifier(driver, vd_column))
                )));
            laravel::db::col(num_column).eq(rut.num) & upper_column.eq(rut.vd.to_ascii_uppercase())
        }
        None => laravel::db::col(num_column).eq(rut.num),
    };

    let skipped = ignored.map(|(id_column, id)| laravel::db::col(id_column).ne(id));

    connection
        .table(table)
        .filter(condition)
        .filter(skipped)
        .exists()
        .await
}

/// Requires the field's RUT number and verification digit to exist in a database table.
///
/// Rejects unparseable, invalid, or blacklisted RUTs without querying, and compares `vd_column`
/// case-insensitively with `UPPER(...)`. Requires the `database` feature.
#[cfg(feature = "database")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RutExists {
    /// Table queried on the default connection, such as `"users"`.
    table: String,
    /// Column holding the RUT number, such as `"rut_num"`.
    num_column: String,
    /// Column holding the verification digit, such as `"rut_vd"`.
    vd_column: String,
}

#[cfg(feature = "database")]
impl RutExists {
    /// Builds a rule that checks `num_column` and `vd_column` of `table`.
    #[must_use]
    pub fn new(
        table: impl Into<String>,
        num_column: impl Into<String>,
        vd_column: impl Into<String>,
    ) -> Self {
        Self {
            table: table.into(),
            num_column: num_column.into(),
            vd_column: vd_column.into(),
        }
    }
}

#[cfg(feature = "database")]
impl ValidationRule for RutExists {
    /// Rejects the field when no row of the table holds the RUT.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(rut) = checked_rut(field) else {
            return Err(field.reject(NOT_FOUND_MESSAGE));
        };

        if rut_row_exists(
            &self.table,
            &self.num_column,
            Some(&self.vd_column),
            None,
            &rut,
        )
        .await?
        {
            Ok(())
        } else {
            Err(field.reject(NOT_FOUND_MESSAGE))
        }
    }
}

/// Requires the field's RUT to be absent from a database table, optionally ignoring one row.
///
/// Call [`RutUnique::ignore`] when updating a record so it does not collide with its own RUT.
/// Compares `vd_column` case-insensitively with `UPPER(...)`. Requires the `database` feature.
#[cfg(feature = "database")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RutUnique {
    /// Table queried on the default connection, such as `"users"`.
    table: String,
    /// Column holding the RUT number, such as `"rut_num"`.
    num_column: String,
    /// Column holding the verification digit, such as `"rut_vd"`.
    vd_column: String,
    /// Identity column compared by [`ignore`](Self::ignore), `"id"` when set.
    id_column: Option<String>,
    /// Primary key of the skipped row, set by [`ignore`](Self::ignore).
    ignore: Option<i64>,
}

#[cfg(feature = "database")]
impl RutUnique {
    /// Builds a rule that checks `num_column` and `vd_column` of `table`.
    #[must_use]
    pub fn new(
        table: impl Into<String>,
        num_column: impl Into<String>,
        vd_column: impl Into<String>,
    ) -> Self {
        Self {
            table: table.into(),
            num_column: num_column.into(),
            vd_column: vd_column.into(),
            id_column: None,
            ignore: None,
        }
    }

    /// Skips the row whose `"id"` column equals `id`.
    ///
    /// Use this when updating a record so it does not fail against its own stored RUT.
    #[must_use]
    pub fn ignore(mut self, id: i64) -> Self {
        self.id_column = Some("id".to_owned());
        self.ignore = Some(id);
        self
    }
}

#[cfg(feature = "database")]
impl ValidationRule for RutUnique {
    /// Rejects the field when any non-ignored row of the table holds the RUT.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(rut) = checked_rut(field) else {
            return Err(field.reject(TAKEN_MESSAGE));
        };

        let ignored = self
            .ignore
            .map(|id| (self.id_column.as_deref().unwrap_or("id"), id));

        if rut_row_exists(
            &self.table,
            &self.num_column,
            Some(&self.vd_column),
            ignored,
            &rut,
        )
        .await?
        {
            Err(field.reject(TAKEN_MESSAGE))
        } else {
            Ok(())
        }
    }
}

/// Requires the field's RUT number alone to exist in a database table.
///
/// Validates the submitted RUT before querying and compares only `num_column`, ignoring the
/// verification digit column. Requires the `database` feature.
#[cfg(feature = "database")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumExists {
    /// Table queried on the default connection, such as `"users"`.
    table: String,
    /// Column holding the RUT number, such as `"rut_num"`.
    num_column: String,
}

#[cfg(feature = "database")]
impl NumExists {
    /// Builds a rule that checks `num_column` of `table`, without comparing the verification digit.
    #[must_use]
    pub fn new(table: impl Into<String>, num_column: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            num_column: num_column.into(),
        }
    }
}

#[cfg(feature = "database")]
impl ValidationRule for NumExists {
    /// Rejects the field when no row of the table holds the RUT number.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(rut) = checked_rut(field) else {
            return Err(field.reject(NOT_FOUND_MESSAGE));
        };

        if rut_row_exists(&self.table, &self.num_column, None, None, &rut).await? {
            Ok(())
        } else {
            Err(field.reject(NOT_FOUND_MESSAGE))
        }
    }
}

/// Requires the field's RUT number alone to be absent from a database table.
///
/// Validates the submitted RUT before querying and compares only `num_column`. Call
/// [`NumUnique::ignore`] to skip an existing row when updating. Requires the `database` feature.
#[cfg(feature = "database")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumUnique {
    /// Table queried on the default connection, such as `"users"`.
    table: String,
    /// Column holding the RUT number, such as `"rut_num"`.
    num_column: String,
    /// Identity column compared by [`ignore`](Self::ignore), `"id"` when set.
    id_column: Option<String>,
    /// Primary key of the skipped row, set by [`ignore`](Self::ignore).
    ignore: Option<i64>,
}

#[cfg(feature = "database")]
impl NumUnique {
    /// Builds a rule that checks `num_column` of `table`, without comparing the verification digit.
    #[must_use]
    pub fn new(table: impl Into<String>, num_column: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            num_column: num_column.into(),
            id_column: None,
            ignore: None,
        }
    }

    /// Skips the row whose `"id"` column equals `id`.
    ///
    /// Use this when updating a record so it does not fail against its own stored number.
    #[must_use]
    pub fn ignore(mut self, id: i64) -> Self {
        self.id_column = Some("id".to_owned());
        self.ignore = Some(id);
        self
    }
}

#[cfg(feature = "database")]
impl ValidationRule for NumUnique {
    /// Rejects the field when a row of the table, other than the ignored row, holds the RUT number.
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(rut) = checked_rut(field) else {
            return Err(field.reject(TAKEN_MESSAGE));
        };

        let ignored = self
            .ignore
            .map(|id| (self.id_column.as_deref().unwrap_or("id"), id));

        if rut_row_exists(&self.table, &self.num_column, None, ignored, &rut).await? {
            Err(field.reject(TAKEN_MESSAGE))
        } else {
            Ok(())
        }
    }
}
