//! Laravel Rust service provider that registers [`RutConfig`] defaults and applies them at boot.

use laravel::config::{Config, Env};
use laravel::container::Container;
use laravel::foundation::ServiceProvider;

use crate::config::RutConfig;
use crate::globals;

/// Registers [`RutConfig`] and loads its values into [`crate::globals`] when the application boots.
///
/// Custom validation rules need no registration in Laravel Rust, so [`ServiceProvider::register`]
/// stays empty. Add this provider through `Application::configure().with_providers(..)`:
///
/// ```no_run
/// use laracrust_rut::provider::RutServiceProvider;
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(RutServiceProvider);
/// });
/// ```
pub struct RutServiceProvider;

impl ServiceProvider for RutServiceProvider {
    /// Registers [`RutConfig::default`] before `with_config` callbacks run.
    ///
    /// Applications can override fields in `with_config` via `config.set(RutConfig { .. })` or
    /// `config.section_mut::<RutConfig>()` before boot runs.
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(RutConfig::default());
    }

    /// Applies the resolved [`RutConfig`] section to [`crate::globals`].
    ///
    /// Copies `format`, `uppercase`, `json_format`, and `blacklist_dummy_ruts` from
    /// `app.config().section::<RutConfig>()` once at boot.
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let config = app.config().section::<RutConfig>();

        globals::set_default_format(config.format);
        globals::set_uppercase(config.uppercase);
        globals::set_json_format(config.json_format);
        globals::set_blacklist_enabled(config.blacklist_dummy_ruts);

        Ok(())
    }
}
