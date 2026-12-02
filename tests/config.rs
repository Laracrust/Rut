//! Environment-driven configuration and `RutServiceProvider` boot tests.
#![cfg(any(feature = "validation", feature = "database"))]

use std::sync::{Condvar, Mutex, PoisonError};

use laracrust_rut::provider::RutServiceProvider;
use laracrust_rut::{Rut, RutFormat, globals};
use laravel::Application;
use laravel::foundation::{ApplicationBuilder, StartupError};

static GLOBALS_BUSY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// Serializes tests that mutate process-wide globals without holding a `MutexGuard` across `.await`.
///
/// Resets [`globals`] to defaults on acquisition and again on drop so panicking assertions cannot
/// leak state into later tests.
struct GlobalsGuard;

impl Drop for GlobalsGuard {
    fn drop(&mut self) {
        globals::reset();
        let (lock, notify) = &GLOBALS_BUSY;
        let mut busy = lock.lock().unwrap_or_else(PoisonError::into_inner);
        *busy = false;
        notify.notify_one();
    }
}

/// Acquires exclusive access to the process-wide RUT globals and resets them to defaults.
fn lock_globals() -> GlobalsGuard {
    let (lock, notify) = &GLOBALS_BUSY;
    let mut busy = lock.lock().unwrap_or_else(PoisonError::into_inner);
    while *busy {
        busy = notify.wait(busy).unwrap_or_else(PoisonError::into_inner);
    }
    *busy = true;
    drop(busy);
    globals::reset();
    GlobalsGuard
}

/// Configures a test application with [`RutServiceProvider`] registered.
fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(RutServiceProvider);
        })
}

/// Builds the default test application with [`RutServiceProvider`] registered.
fn create() -> Application {
    configure().create()
}

/// Booting with no `RUT_*` environment variables overwrites prior globals with package defaults.
#[laravel::test]
async fn defaults_overwrite_prior_globals_on_boot() -> laravel::Result<()> {
    let _guard = lock_globals();

    // Seed non-default values first to prove provider boot explicitly writes every default.
    globals::set_default_format(RutFormat::Raw);
    globals::set_uppercase(false);
    globals::set_json_format(Some(RutFormat::Basic));
    globals::set_blacklist_enabled(true);

    let app = create();
    app.boot().await?;

    assert_eq!(globals::default_format(), RutFormat::Strict);
    assert!(globals::is_uppercase());
    assert_eq!(globals::json_format(), None);
    assert!(!globals::blacklist_enabled());

    Ok(())
}

/// Booting with all four `RUT_*` environment variables maps each setting into [`globals`].
#[laravel::test]
async fn env_variables_configure_globals_on_boot() -> laravel::Result<()> {
    let _guard = lock_globals();

    let app = configure()
        .with_envs([
            ("RUT_FORMAT", "basic"),
            ("RUT_UPPERCASE", "false"),
            ("RUT_JSON_FORMAT", "raw"),
            ("RUT_BLACKLIST_DUMMY_RUTS", "true"),
        ])
        .create();
    app.boot().await?;

    let rut = Rut::from_num(18_765_432);
    assert_eq!(globals::default_format(), RutFormat::Basic);
    assert_eq!(rut.to_string(), "18765432-7");

    assert!(!globals::is_uppercase());
    assert_eq!(Rut::new(20_490_006, 'k').vd, "k");

    assert_eq!(globals::json_format(), Some(RutFormat::Raw));
    assert_eq!(
        serde_json::to_string(&rut).expect("Rut serializes to JSON"),
        "\"187654327\""
    );

    assert!(globals::blacklist_enabled());

    Ok(())
}

/// An unknown `RUT_FORMAT` value is rejected during application startup before `boot` runs.
#[laravel::test]
fn unknown_rut_format_fails_startup_validation() {
    let _guard = lock_globals();

    let error = configure()
        .with_envs([("RUT_FORMAT", "diagonal")])
        .try_create()
        .expect_err("unknown RUT_FORMAT must fail startup env validation");

    assert!(matches!(error, StartupError::Env(_)));
    let message = error.to_string();
    assert!(
        message.contains("RUT_FORMAT") && message.contains("diagonal"),
        "unexpected startup error: {message}"
    );
}
