//! Framework tests of the RUT validation rules: route `422` flows, strict formatting, the
//! non-implicit skip, the dummy blacklist, and the database-backed rules against SQLite.

mod common;

use laracrust_rut::globals;
use laracrust_rut::rules::{StrictRut, ValidRut};
use laravel::testing::MakesHttpRequests;

/// The input the mandatory-RUT route validates, pairing `required` with the rule.
#[laravel::input]
#[validate(anyone)]
struct StoreUser {
    #[validate(bail, required, ValidRut)]
    rut: String,
}

/// The input whose numeric field proves a JSON number reaches the rule.
#[laravel::input]
#[validate(anyone)]
struct NumericRutInput {
    #[validate(ValidRut)]
    rut: u64,
}

/// The input the strict-format route validates.
#[laravel::input]
#[validate(anyone)]
struct StrictRutInput {
    #[validate(StrictRut)]
    rut: String,
}

/// The input whose optional field proves a missing value skips the non-implicit rule.
#[laravel::input]
#[validate(anyone)]
struct OptionalRutInput {
    #[validate(ValidRut)]
    rut: Option<String>,
}

/// Echoes the submitted RUT after validation, or answers `422` when the rules reject it.
async fn store_user(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: StoreUser = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the numeric RUT after validation.
async fn store_numeric(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<u64>> {
    let input: NumericRutInput = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Boots an application with only the numeric route, which needs no database.
fn configure_numeric() -> laravel::Application {
    laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/numeric-ruts", store_numeric);
            });
        })
        .create()
}

/// Echoes the submitted RUT after the strict rule runs.
async fn store_strict(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: StrictRutInput = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the optional RUT, empty when the body did not carry one.
async fn store_optional(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: OptionalRutInput = request.validate().await?;
    Ok(laravel::axum::Json(input.rut.unwrap_or_default()))
}

/// The inputs the database rules validate against the seeded `users` row.
///
/// Each struct pins one rule configuration, including `.ignore(1)` for the row the test seeds:
/// an in-memory database starts empty, so the first seeded row always takes id `1`.
#[cfg(feature = "database")]
mod db_inputs {
    use laracrust_rut::rules::{NumExists, NumUnique, RutExists, RutUnique};

    /// The input the `RutUnique` route validates.
    #[laravel::input]
    #[validate(anyone)]
    pub struct UniqueRut {
        #[validate(RutUnique::new("users", "rut_num", "rut_vd"))]
        pub rut: String,
    }

    /// The input the `RutUnique` route validates while ignoring the seeded row.
    #[laravel::input]
    #[validate(anyone)]
    pub struct UniqueRutIgnoringSelf {
        #[validate(RutUnique::new("users", "rut_num", "rut_vd").ignore(1))]
        pub rut: String,
    }

    /// The input the `NumUnique` route validates.
    #[laravel::input]
    #[validate(anyone)]
    pub struct UniqueNum {
        #[validate(NumUnique::new("users", "rut_num"))]
        pub rut: String,
    }

    /// The input the `NumUnique` route validates while ignoring the seeded row.
    #[laravel::input]
    #[validate(anyone)]
    pub struct UniqueNumIgnoringSelf {
        #[validate(NumUnique::new("users", "rut_num").ignore(1))]
        pub rut: String,
    }

    /// The input the `RutExists` route validates.
    #[laravel::input]
    #[validate(anyone)]
    pub struct ExistsRut {
        #[validate(RutExists::new("users", "rut_num", "rut_vd"))]
        pub rut: String,
    }

    /// The input the `NumExists` route validates.
    #[laravel::input]
    #[validate(anyone)]
    pub struct ExistsNum {
        #[validate(NumExists::new("users", "rut_num"))]
        pub rut: String,
    }
}

/// Echoes the submitted RUT after `RutUnique` runs against `users`.
#[cfg(feature = "database")]
async fn store_unique_rut(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::UniqueRut = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the submitted RUT after `RutUnique` runs, ignoring the seeded row.
#[cfg(feature = "database")]
async fn store_unique_rut_ignored(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::UniqueRutIgnoringSelf = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the submitted RUT after `NumUnique` runs against `users`.
#[cfg(feature = "database")]
async fn store_unique_num(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::UniqueNum = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the submitted RUT after `NumUnique` runs, ignoring the seeded row.
#[cfg(feature = "database")]
async fn store_unique_num_ignored(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::UniqueNumIgnoringSelf = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the submitted RUT after `RutExists` runs against `users`.
#[cfg(feature = "database")]
async fn store_exists_rut(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::ExistsRut = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// Echoes the submitted RUT after `NumExists` runs against `users`.
#[cfg(feature = "database")]
async fn store_exists_num(
    request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    let input: db_inputs::ExistsNum = request.validate().await?;
    Ok(laravel::axum::Json(input.rut))
}

/// A RUT with a wrong verification digit gets a `422` that names the field.
#[laravel::test(app = common::configure)]
async fn bad_verification_digit_rejects_with_422(app: laravel::Application) {
    let response = app
        .post("/users")
        .json(serde_json::json!({ "rut": "12345678-9" }))
        .await;

    response.assert_status(422);
    response.assert_invalid_messages(&[("rut", "valid RUT")]);
}

/// A valid, strictly formatted RUT passes the route and echoes back.
#[laravel::test(app = common::configure)]
async fn valid_formatted_rut_passes(app: laravel::Application) {
    let response = app
        .post("/users")
        .json(serde_json::json!({ "rut": "12.345.678-5" }))
        .await;

    response.assert_ok();
    response.assert_valid(&[]);
    assert_eq!(response.json(), serde_json::json!("12.345.678-5"));
}

/// A RUT sent as a JSON number is read by its digits: the last one is the verification digit.
#[laravel::test(app = configure_numeric)]
async fn json_number_is_read_as_a_rut(app: laravel::Application) {
    let response = app
        .post("/numeric-ruts")
        .json(serde_json::json!({ "rut": 123456785 }))
        .await;

    response.assert_ok();
    assert_eq!(response.json(), serde_json::json!(123456785));

    let response = app
        .post("/numeric-ruts")
        .json(serde_json::json!({ "rut": 123456789 }))
        .await;

    response.assert_status(422);
    response.assert_invalid_messages(&[("rut", "valid RUT")]);
}

/// The strict rule rejects a parseable RUT whose raw string is not in strict format.
#[laravel::test(app = common::configure)]
async fn strict_rut_rejects_unformatted_string(app: laravel::Application) {
    let response = app
        .post("/strict-ruts")
        .json(serde_json::json!({ "rut": "123456785" }))
        .await;

    response.assert_status(422);
    response.assert_invalid_messages(&[("rut", "properly formatted")]);
}

/// The strict rule accepts the exact strict format.
#[laravel::test(app = common::configure)]
async fn strict_rut_accepts_strict_format(app: laravel::Application) {
    let response = app
        .post("/strict-ruts")
        .json(serde_json::json!({ "rut": "12.345.678-5" }))
        .await;

    response.assert_ok();
    response.assert_valid(&[]);
}

/// A missing optional field skips the non-implicit rule, so an empty body passes.
#[laravel::test(app = common::configure)]
async fn missing_optional_rut_skips_the_rule(app: laravel::Application) {
    let response = app.post("/optional-ruts").json(serde_json::json!({})).await;

    response.assert_ok();
    response.assert_valid(&[]);
    assert_eq!(response.json(), serde_json::json!(""));
}

/// A dummy RUT is rejected while the blacklist is enabled and passes while it is disabled.
///
/// The test toggles the process-wide switch and restores it before asserting, so a failing
/// assertion never leaks state into tests running in parallel.
#[laravel::test(app = common::configure)]
async fn dummy_rut_follows_the_blacklist_switch(app: laravel::Application) {
    globals::set_blacklist_enabled(true);
    let rejected = app
        .post("/users")
        .json(serde_json::json!({ "rut": "77.777.777-7" }))
        .await;
    globals::set_blacklist_enabled(false);

    rejected.assert_status(422);
    rejected.assert_invalid_messages(&[("rut", "valid RUT")]);

    let accepted = app
        .post("/users")
        .json(serde_json::json!({ "rut": "77.777.777-7" }))
        .await;

    accepted.assert_ok();
    accepted.assert_valid(&[]);
}

/// The seeded RUT is already taken, and ignoring the seeded row's id clears it.
#[cfg(feature = "database")]
#[laravel::test(app = common::configure)]
async fn rut_unique_reports_taken_and_ignores_own_row(
    app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;
    let id = common::seed_user(20_490_006, "K").await?;
    assert_eq!(
        id, 1,
        "the first seeded row must hold id 1 for the `.ignore(1)` rules"
    );

    let taken = app
        .post("/unique-ruts")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    taken.assert_status(422);
    taken.assert_invalid_messages(&[("rut", "already been taken")]);

    let own_row = app
        .post("/unique-ruts-ignored")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    own_row.assert_ok();
    own_row.assert_valid(&[]);

    Ok(())
}

/// The seeded number is already taken regardless of the digit, and ignoring its row clears it.
#[cfg(feature = "database")]
#[laravel::test(app = common::configure)]
async fn num_unique_reports_taken_and_ignores_own_row(
    app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;
    common::seed_user(20_490_006, "K").await?;

    let taken = app
        .post("/unique-nums")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    taken.assert_status(422);
    taken.assert_invalid_messages(&[("rut", "already been taken")]);

    let own_row = app
        .post("/unique-nums-ignored")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    own_row.assert_ok();
    own_row.assert_valid(&[]);

    Ok(())
}

/// `RutExists` finds the stored RUT with either case of the stored digit.
///
/// The row stores a lowercase `k`, so the `UPPER(rut_vd)` comparison must fold the column, not
/// only the bind, for the uppercase submission to match.
#[cfg(feature = "database")]
#[laravel::test(app = common::configure)]
async fn rut_exists_matches_stored_rows_case_insensitively(
    app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;
    common::seed_user(20_490_006, "k").await?;

    let found = app
        .post("/exists-ruts")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    found.assert_ok();
    found.assert_valid(&[]);

    Ok(())
}

/// An unknown or invalid RUT gets the exists message without the rule querying.
#[cfg(feature = "database")]
#[laravel::test(app = common::configure)]
async fn rut_exists_rejects_unknown_and_invalid_ruts(
    app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;
    common::seed_user(20_490_006, "K").await?;

    // A valid RUT that no row holds gets the "selected" message.
    let unknown = app
        .post("/exists-ruts")
        .json(serde_json::json!({ "rut": "12.345.678-5" }))
        .await;

    unknown.assert_status(422);
    unknown.assert_invalid_messages(&[("rut", "selected")]);

    // A wrong verification digit fails the parse check before any query runs.
    let invalid = app
        .post("/exists-ruts")
        .json(serde_json::json!({ "rut": "12345678-9" }))
        .await;

    invalid.assert_status(422);
    invalid.assert_invalid_messages(&[("rut", "selected")]);

    Ok(())
}

/// `NumExists` finds the row by number alone, whatever digit the row stores.
#[cfg(feature = "database")]
#[laravel::test(app = common::configure)]
async fn num_exists_checks_the_number_only(app: laravel::Application) -> laravel::Result<()> {
    common::create_users_table().await?;
    // The stored digit differs from the true verification digit of 20490006 (`K`), which the
    // number-only rule must ignore.
    common::seed_user(20_490_006, "0").await?;

    let found = app
        .post("/exists-nums")
        .json(serde_json::json!({ "rut": "20.490.006-K" }))
        .await;

    found.assert_ok();
    found.assert_valid(&[]);

    // A valid RUT whose number no row holds gets the "selected" message.
    let unknown = app
        .post("/exists-nums")
        .json(serde_json::json!({ "rut": "18.765.432-7" }))
        .await;

    unknown.assert_status(422);
    unknown.assert_invalid_messages(&[("rut", "selected")]);

    Ok(())
}
