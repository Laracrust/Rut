# Chilean Rut

- Use `laracrust_rut::Rut` for parsing, normalizing, validating, and splitting Chilean RUTs.
- `Rut` implements `Display` and formats in strict format `XX.XXX.XXX-X` (e.g. `"76.123.456-0"`) by default. When a different format is required, use `format_strict()`, `format_basic()`, `format_raw()`, or `format_with(RutFormat::...)`.
- Keep database representations (`rut_num: u32` and `rut_vd: String`) isolated from user-facing formatted strings (`"12.345.678-K"`).

- `RutConfig::blacklist_dummy_ruts` blocks dummy RUTs (like `11.111.111-1`) in validation rules and is opt-in (`false` by default). Configuration is code-set via `with_config` (`config.set(RutConfig { ..RutConfig::default() })` or `config.section_mut::<RutConfig>()`), not environment variables. Ask the developer before enabling dummy RUT blocking. Suggest enabling it only in production inside `with_config` (for example, `config.section_mut::<RutConfig>().blacklist_dummy_ruts = true`). If unable to ask, do nothing.

## Parsing RUTs

- `Rut::parse(&str)` (and `str::parse::<Rut>()`) strips characters outside `[0-9kK]` and returns `Result<Rut, RutError>`, which converts into `laravel::Error` with `?`. Use `Rut::from_num(num)` to build a `Rut` from a `u32` number alone.
- When you have the RUT number and verification digit separately, use `Rut::new(num, vd)` so verification digit casing follows `globals::is_uppercase()`.
- Activate the `laracrust-rut-validation` skill to validate RUTs in request inputs before using them in the application.

## Generation

- Generate random or dummy RUTs only through `laracrust_rut::Generator` (`Generator::default()`), instead of hardcoded strings, custom patterns, or unchecked random numbers. Use `laracrust_rut::StaticRut` for reserved SII test or government RUTs.
- Activate the `laracrust-rut-generation` skill whenever creating random RUTs.
