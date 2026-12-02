//! Code-set configuration and `RutServiceProvider` boot tests.
#![cfg(any(feature = "validation", feature = "database"))]

use std::sync::{Condvar, Mutex, PoisonError};

use laracrust_rut::provider::RutServiceProvider;
use laracrust_rut::{Rut, RutConfig, RutFormat, globals};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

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

/// Booting with no configuration overrides overwrites prior globals with package defaults.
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

/// Replacing the entire [`RutConfig`] in `with_config` maps every field into [`globals`] at boot.
#[laravel::test]
async fn full_struct_override_configures_globals_on_boot() -> laravel::Result<()> {
    let _guard = lock_globals();

    let app = configure()
        .with_config(|config, _| {
            config.set(RutConfig {
                format: RutFormat::Basic,
                uppercase: false,
                json_format: Some(RutFormat::Raw),
                blacklist_dummy_ruts: true,
            });
        })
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

/// Mutating one field via `config.section_mut::<RutConfig>()` applies that change while preserving defaults.
#[laravel::test]
async fn targeted_section_mut_override_configures_globals_on_boot() -> laravel::Result<()> {
    let _guard = lock_globals();

    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<RutConfig>().format = RutFormat::Raw;
        })
        .create();
    app.boot().await?;

    let rut = Rut::from_num(18_765_432);
    assert_eq!(globals::default_format(), RutFormat::Raw);
    assert_eq!(rut.to_string(), "187654327");
    assert!(globals::is_uppercase());
    assert_eq!(globals::json_format(), None);
    assert!(!globals::blacklist_enabled());

    Ok(())
}
