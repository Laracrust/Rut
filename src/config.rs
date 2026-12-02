//! Package configuration section for Chilean RUT formatting, casing, and dummy-blacklist rules.

use laravel::config::Section;

use crate::format::RutFormat;

/// Environment-driven settings for Chilean RUT formatting, casing, and dummy-blacklist rules.
///
/// Register [`RutServiceProvider`](crate::provider::RutServiceProvider) to discover this section
/// automatically and apply its values to [`crate::globals`] at boot. Applications can override
/// fields in `with_config`:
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
///     .with_config(|config, _env| {
///         config.section_mut::<RutConfig>().format = RutFormat::Basic;
///     });
/// ```
#[derive(Debug, Clone, Section)]
pub struct RutConfig {
    /// Default string style (`strict`, `basic`, or `raw`) used by [`Rut::format`](crate::Rut::format) and `Display`.
    #[env("RUT_FORMAT", default = RutFormat::Strict)]
    pub format: RutFormat,
    /// Whether new [`Rut`](crate::Rut) instances store an uppercase (`"K"`) verification digit.
    #[env("RUT_UPPERCASE", default = true)]
    pub uppercase: bool,
    /// Optional style override (`strict`, `basic`, or `raw`) used when serializing a [`Rut`](crate::Rut) with Serde.
    #[env("RUT_JSON_FORMAT")]
    pub json_format: Option<RutFormat>,
    /// Whether validation rules reject RUT numbers in the dummy blacklist, such as `11_111_111`.
    #[env("RUT_BLACKLIST_DUMMY_RUTS", default = false)]
    pub blacklist_dummy_ruts: bool,
}
