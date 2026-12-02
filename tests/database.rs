//! Database tests of the embedded `Rut`: SQLite round-trip through the `rut_num`/`rut_vd`
//! columns, whole-value and typed sub-column filters, the category helpers, and update writes.
#![cfg(feature = "database")]

mod common;

use common::User;
use laracrust_rut::Rut;
use laracrust_rut::database::{
    is_company, is_contingency, is_investment_company, is_investor, is_permanent, is_person,
    is_temporal,
};
use laravel::db;
use laravel::model::{create, update};

/// Echoes the submitted RUT after validation.
///
/// `common::configure` routes these handlers in every test binary, and the database tests never
/// post HTTP requests, so the bodies are placeholders that only keep the routes compilable.
async fn store_user(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the strict-rule route.
async fn store_strict(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the optional-rule route.
async fn store_optional(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `RutUnique` route.
async fn store_unique_rut(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `RutUnique` route with `.ignore()`.
async fn store_unique_rut_ignored(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `NumUnique` route.
async fn store_unique_num(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `NumUnique` route with `.ignore()`.
async fn store_unique_num_ignored(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `RutExists` route.
async fn store_exists_rut(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// Placeholder for the `NumExists` route.
async fn store_exists_num(
    _request: laravel::http::Request,
) -> laravel::Result<laravel::axum::Json<String>> {
    Ok(laravel::axum::Json(String::new()))
}

/// A created `Rut` round-trips: the model carries it, the row stores it in `rut_num`/`rut_vd`,
/// and a whole-value filter finds the row again.
#[laravel::test(app = common::configure)]
async fn rut_round_trips_through_the_embed_columns(
    _app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;

    let rut = Rut::parse("20.490.006-K")?;
    let user = create!(User {
        name: "Tester",
        rut: rut.clone(),
    })
    .await?;
    assert_eq!(user.rut, rut);

    let stored_num = db::table("users").value::<i64>("rut_num").await?;
    assert_eq!(stored_num, Some(20_490_006));
    let stored_vd = db::table("users").value::<String>("rut_vd").await?;
    assert_eq!(stored_vd.as_deref(), Some("K"));

    let found = User::first_where(User::rut.eq(&rut))
        .await?
        .expect("the created user row");
    assert_eq!(found.rut, rut);
    assert_eq!(found.name, "Tester");

    Ok(())
}

/// Filters find the row by the whole embedded value and by the typed `rut_num` sub-column alone.
#[laravel::test(app = common::configure)]
async fn whole_value_and_number_filters_find_the_created_rut(
    _app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;

    let rut = Rut::parse("20.490.006-K")?;
    create!(User {
        name: "Tester",
        rut: rut.clone(),
    })
    .await?;

    // The whole value: number and verification digit together.
    let by_rut = User::query()
        .filter(User::rut.eq(&rut))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(by_rut, [20_490_006]);

    // Only the number, whatever digit the row stores.
    let by_num = User::query()
        .filter(User::rut.num.eq(20_490_006))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(by_num, [20_490_006]);

    // Another number matches no row.
    let by_other_num = User::query()
        .filter(User::rut.num.eq(18_765_432))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(by_other_num, [] as [u32; 0]);

    Ok(())
}

/// Each category helper filters exactly the numbers inside its boundaries, including both ends.
#[laravel::test(app = common::configure)]
async fn category_helpers_filter_number_ranges(_app: laravel::Application) -> laravel::Result<()> {
    common::create_users_table().await?;

    for (name, num) in [
        ("person", 20_490_006_u32),
        ("person-boundary", 45_999_999),
        ("investor", 46_000_000),
        ("investor-boundary", 46_999_999),
        ("investment-company", 47_123_456),
        ("contingency", 48_123_456),
        ("company", 61_234_001),
        ("company-boundary", 99_999_999),
        ("temporal", 100_000_000),
        ("temporal-late", 112_223_333),
    ] {
        create!(User {
            name,
            rut: Rut::from_num(num),
        })
        .await?;
    }

    let people = User::query()
        .filter(is_person(User::rut.num))
        .order_by(User::rut.num.asc())
        .pluck(User::rut.num)
        .await?;
    assert_eq!(people, [20_490_006, 45_999_999]);

    let investors = User::query()
        .filter(is_investor(User::rut.num))
        .order_by(User::rut.num.asc())
        .pluck(User::rut.num)
        .await?;
    assert_eq!(investors, [46_000_000, 46_999_999]);

    let investment_companies = User::query()
        .filter(is_investment_company(User::rut.num))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(investment_companies, [47_123_456]);

    let contingencies = User::query()
        .filter(is_contingency(User::rut.num))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(contingencies, [48_123_456]);

    let companies = User::query()
        .filter(is_company(User::rut.num))
        .order_by(User::rut.num.asc())
        .pluck(User::rut.num)
        .await?;
    assert_eq!(companies, [61_234_001, 99_999_999]);

    let temporals = User::query()
        .filter(is_temporal(User::rut.num))
        .order_by(User::rut.num.asc())
        .pluck(User::rut.num)
        .await?;
    assert_eq!(temporals, [100_000_000, 112_223_333]);

    let permanents = User::query()
        .filter(is_permanent(User::rut.num))
        .order_by(User::rut.num.asc())
        .pluck(User::rut.num)
        .await?;
    assert_eq!(
        permanents,
        [
            20_490_006, 45_999_999, 46_000_000, 46_999_999, 47_123_456, 48_123_456, 61_234_001,
            99_999_999
        ]
    );

    Ok(())
}

/// A whole-value `ne` excludes only rows holding the other RUT, and `eq` on it matches nothing.
#[laravel::test(app = common::configure)]
async fn whole_value_ne_excludes_only_the_other_rut(
    _app: laravel::Application,
) -> laravel::Result<()> {
    common::create_users_table().await?;

    let stored = Rut::from_num(20_490_006);
    create!(User {
        name: "One",
        rut: stored.clone(),
    })
    .await?;

    let other = Rut::from_num(18_765_432);

    let equal_to_other = User::query()
        .filter(User::rut.eq(&other))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(equal_to_other, [] as [u32; 0]);

    let not_other = User::query()
        .filter(User::rut.ne(&other))
        .pluck(User::rut.num)
        .await?;
    assert_eq!(not_other, [20_490_006]);

    Ok(())
}

/// An `update!` with a new `Rut` writes both embed columns, and the re-read row carries them.
#[laravel::test(app = common::configure)]
async fn update_persists_a_changed_rut(_app: laravel::Application) -> laravel::Result<()> {
    common::create_users_table().await?;

    let original = Rut::parse("20.490.006-K")?;
    let changed = Rut::parse("18.765.432-7")?;
    let mut user = create!(User {
        name: "Updater",
        rut: original,
    })
    .await?;

    update!(user {
        rut: changed.clone()
    })
    .await?;
    assert_eq!(user.rut, changed);

    let stored_num = db::table("users")
        .filter(db::col("id").eq(user.id))
        .value::<i64>("rut_num")
        .await?;
    assert_eq!(stored_num, Some(18_765_432));

    let stored_vd = db::table("users")
        .filter(db::col("id").eq(user.id))
        .value::<String>("rut_vd")
        .await?;
    assert_eq!(stored_vd.as_deref(), Some("7"));

    Ok(())
}
