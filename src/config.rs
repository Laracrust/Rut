//! Package configuration for Chilean RUT formatting, casing, and dummy-blacklist rules.

use crate::format::RutFormat;

/// Code-set settings for Chilean RUT formatting, casing, and dummy-blacklist rules.
///
/// Register [`RutServiceProvider`](crate::provider::RutServiceProvider) to populate this section
/// with [`RutConfig::default`] and apply its values to [`crate::globals`] at boot. Applications
/// override settings in `with_config` by replacing the struct or mutating individual fields:
///
/// ```no_run
/// use laracrust_rut::RutFormat;
/// use laracrust_rut::config::RutConfig;
/// use laracrust_rut::provider::RutServiceProvider;
/// use laravel::Application;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(RutServiceProvider);
///     })
///     .with_config(|config, _| {
///         config.set(RutConfig {
///             format: RutFormat::Basic,
///             ..RutConfig::default()
///         });
///     });
/// ```
///
/// To change a single field without constructing the whole struct, mutate the section directly:
/// `config.section_mut::<RutConfig>().format = RutFormat::Basic`.
#[derive(Debug, Clone)]
pub struct RutConfig {
    /// Default string style (`Strict`, `Basic`, or `Raw`) used by [`Rut::format`](crate::Rut::format) and `Display`.
    pub format: RutFormat,
    /// Whether new [`Rut`](crate::Rut) instances store an uppercase (`"K"`) verification digit.
    pub uppercase: bool,
    /// Optional style override (`Strict`, `Basic`, or `Raw`) used when serializing a [`Rut`](crate::Rut) with Serde.
    pub json_format: Option<RutFormat>,
    /// Whether validation rules reject RUT numbers in the dummy blacklist, such as `11_111_111`.
    pub blacklist_dummy_ruts: bool,
}

impl Default for RutConfig {
    /// Returns package defaults: `RutFormat::Strict`, uppercase verification digits, no JSON
    /// format override, and the dummy blacklist disabled.
    fn default() -> Self {
        Self {
            format: RutFormat::Strict,
            uppercase: true,
            json_format: None,
            blacklist_dummy_ruts: false,
        }
    }
}
