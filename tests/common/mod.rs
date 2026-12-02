//! Shared application factory, test model, and database helpers for the framework tests.

use laravel::Application;

// Only the `User` model below uses `Rut`, and the model exists with the database feature alone.
#[cfg(feature = "database")]
use laracrust_rut::Rut;

/// The test model holding an embedded [`Rut`] across the `rut_num` and `rut_vd` columns.
///
/// Both test targets include this module, but only the database tests create rows with it.
#[cfg(feature = "database")]
#[allow(dead_code)]
#[laravel::model::model]
pub struct User {
    /// Autoincrement key the database assigns.
    pub id: i64,
    /// Free-form name the assertions can filter by.
    pub name: String,
    /// The RUT, stored as the `rut_num` and `rut_vd` columns.
    #[embed]
    pub rut: Rut,
}

/// Builds the application every framework test boots: in-memory SQLite, refreshed per test.
///
/// `#[laravel::test]` calls the factory directly, so it returns the booted [`Application`]
/// instead of the builder. The database lives in memory (`DATABASE_URL=sqlite::memory:`) with a
/// single pooled connection, which the framework requires for in-memory SQLite, so every test
/// starts from an empty schema and each binary gets its own database.
pub fn configure() -> Application {
    // Handlers live in the test crate root and are routed by name, so each test posts JSON to
    // the input struct it exercises.
    #[cfg(feature = "database")]
    use crate::{
        store_exists_num, store_exists_rut, store_unique_num, store_unique_num_ignored,
        store_unique_rut, store_unique_rut_ignored,
    };
    use crate::{store_optional, store_strict, store_user};

    let builder = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_MAX_CONNECTIONS", "1"),
        ]);

    // `refresh_database` exists only with the framework's database feature, the same feature the
    // database-backed tests and routes below need.
    #[cfg(feature = "database")]
    let builder = builder.refresh_database();

    builder
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/users", store_user);
                route.post("/strict-ruts", store_strict);
                route.post("/optional-ruts", store_optional);

                #[cfg(feature = "database")]
                route.post("/unique-ruts", store_unique_rut);
                #[cfg(feature = "database")]
                route.post("/unique-ruts-ignored", store_unique_rut_ignored);
                #[cfg(feature = "database")]
                route.post("/unique-nums", store_unique_num);
                #[cfg(feature = "database")]
                route.post("/unique-nums-ignored", store_unique_num_ignored);
                #[cfg(feature = "database")]
                route.post("/exists-ruts", store_exists_rut);
                #[cfg(feature = "database")]
                route.post("/exists-nums", store_exists_num);
            });
        })
        .create()
}

/// Creates the `users` table the database-rule tests query: an autoincrement `id`, a nullable
/// `name`, and the nullable `rut_num`/`rut_vd` columns the rules check and the [`User`] embed uses.
///
/// The RUT columns come from [`laracrust_rut::database::rut_columns_nullable`], the same helper a
/// package migration would call, so the tests exercise the shipped schema helper. They stay
/// nullable to hold the shape the Phase-4 rule tests seeded.
///
/// SCHEMA MECHANISM: package migrations would need a `database/migrations` directory compiled by
/// `db::migrations!` plus a `build.rs` rerun-if-changed line, both outside this phase's file
/// allow-list, so each test creates the schema directly through the schema builder. In-memory
/// SQLite gives every test application its own empty database, so the per-test DDL cannot collide.
#[cfg(feature = "database")]
pub async fn create_users_table() -> laravel::Result<()> {
    use laracrust_rut::database::rut_columns_nullable;

    let connection = laravel::db::default_connection()?;

    connection
        .schema()
        .create("users", |table| {
            table.id();
            table.string("name").nullable();
            rut_columns_nullable(table, "rut");
        })
        .await
}

/// Inserts a user row holding `rut_num` and `rut_vd`, returning the new row's autoincrement id.
///
/// The id lets the unique-rule tests call `.ignore(id)` against the row they seeded. Only the
/// rules test target seeds rows this way; the database tests build rows through the model.
#[cfg(feature = "database")]
#[allow(dead_code)]
pub async fn seed_user(rut_num: i64, rut_vd: &str) -> laravel::Result<i64> {
    laravel::db::table("users")
        .insert([laravel::db::values! {
            name: "Tester",
            rut_num: rut_num,
            rut_vd: rut_vd,
        }])
        .await?;

    let id: Option<i64> = laravel::db::table("users")
        .filter(laravel::db::col("rut_num").eq(rut_num))
        .value(laravel::db::col("id"))
        .await?;

    id.ok_or_else(|| laravel::Error::msg("the seeded user row is missing its id"))
}
