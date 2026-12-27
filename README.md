# Rut

[![Latest Version on crates.io](https://img.shields.io/crates/v/laracrust-rut.svg)](https://crates.io/crates/laracrust-rut)
[![Documentation](https://docs.rs/laracrust-rut/badge.svg)](https://docs.rs/laracrust-rut)
[![Latest stable test run](https://github.com/Laracrust/Rut/workflows/Tests/badge.svg)](https://github.com/Laracrust/Rut/actions)
[![Codecov coverage](https://codecov.io/gh/Laracrust/Rut/graph/badge.svg)](https://codecov.io/gh/Laracrust/Rut)

Tools to parse, validate and generate Chilean RUT in Laravel Rust.

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("18.765.432-7")?;

if rut.is_valid() {
    println!("Your RUT is valid!");
}
```

## Keep this package free

[![](.github/assets/support.png)](https://github.com/sponsors/DarkGhostHunter)

Your support allows me to keep this package free, up-to-date and maintainable. Alternatively, you can **spread the word on social media**.

## Requirements

* Rust 1.99 or later (edition 2024)
* Laravel Rust 0.7 (`laravel-rust`)

## Installation

Fire up Cargo and require it into your project:

```bash
cargo add laracrust-rut
```

For full Laravel Rust integration including model embeds and database validation rules, enable the `full` feature:

```bash
cargo add laracrust-rut --features full
```

To use only the pure RUT value object, generator, and `StaticRut` without `laravel-rust`:

```bash
cargo add laracrust-rut --no-default-features
```

### Cargo features

| Feature | Default | Enables |
|---|---|---|
| `validation` | Yes | `ValidRut`, `StrictRut`, `RutConfig`, and `RutServiceProvider` |
| `database` | No | `db::Embed` on `Rut`, `database` schema/scope helpers, `RutConfig`, `RutServiceProvider`, and `laravel-rust/database-sqlite` |
| `full` | No | Both `validation` and `database` (including `RutExists`, `RutUnique`, `NumExists`, `NumUnique`) |

Register `RutServiceProvider` when configuring your application to register `RutConfig` defaults and apply them at boot:

```rust
use laracrust_rut::RutServiceProvider;
use laravel::Application;

Application::configure().with_providers(|providers| {
    providers.add(RutServiceProvider);
});
```

Everyday types are also available from `laracrust_rut::prelude::*`.

## Creating a RUT

To create a RUT from an already **valid** source, construct a `Rut` with the base number and verification digit separately:

```rust
use laracrust_rut::Rut;

let rut = Rut::new(5_138_171, '8');
```

If you only have the number, `from_num()` computes the module-11 verification digit automatically:

```rust
use laracrust_rut::Rut;

let rut = Rut::from_num(5_138_171); // "5.138.171-8"
```

Otherwise, use `parse()` (or `str::parse`) to create a `Rut` from a single string. It strips every character outside `[0-9kK]` and returns `Err(RutError::Empty { chars })` when fewer than 2 valid characters remain, or `Err(RutError::Invalid)` when the numeric prefix cannot parse as `u32`. `RutError` converts into `laravel::Error` with `?`.

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("5.138.171-8")?;
let (num, vd) = Rut::split("5.138.171-8")?; // (5_138_171, '8')
let check_digit = Rut::verify_digit_of(5_138_171); // '8'
```

## RUT Types

Officially, there are six types of RUT. To differentiate between them, use the `is_*()` predicate methods on `Rut`:

| RUT Type | From | To | Type Check |
|---|---|---|---|
| Person | `100.000` | `45.999.999` | `is_person()` |
| Foreign Investor Person | `46.000.000` | `46.999.999` | `is_investor()` |
| Foreign Investor Company | `47.000.000` | `47.999.999` | `is_investment_company()` |
| Contingency | `48.000.000` | `59.999.999` | `is_contingency()` |
| Company | `60.000.000` | `99.999.999` | `is_company()` |
| Temporal | `100.000.000` | `200.000.000` | `is_temporal()` |

Additionally, `is_permanent()` returns `true` when the RUT number is below `100_000_000` (`Rut::TEMPORAL_BASE`):

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("76.482.465-2")?;

assert!(rut.is_permanent());
assert!(!rut.is_temporal());
```

> [!IMPORTANT]
>
> This package considers a RUT valid when its number is between `100_000` (`Rut::MIN`) and `200_000_000` (`Rut::MAX`), inclusive. Most (if not all) people using `99_999` or lower RUT numbers are deceased.

## Generating RUTs

The crate provides `Generator`, an immutable `Copy` builder for creating random, mathematically valid RUTs.

`Generator::default()` makes a `Vec<Rut>` of 15 RUTs over `Rut::MIN..=Rut::MAX`. Call `with_iterations(n)` to choose the count, or `make_one()` to create a single `Rut` directly:

```rust
use laracrust_rut::Generator;

let ruts = Generator::default().with_iterations(10).make()?;
let rut = Generator::default().make_one();
```

Use the `as_*()` methods to restrict generation to a specific RUT category, or `between(min, max)` for a custom inclusive range:

```rust
use laracrust_rut::Generator;

let people = Generator::default().as_people().with_iterations(10).make()?;
let companies = Generator::default().as_companies().with_iterations(10).make()?;
let temporal = Generator::default().as_temporal().make_one();
let custom = Generator::default().between(10_000_000, 30_000_000).with_iterations(50).make()?;
```

Available category builders: `as_people()`, `as_investors()`, `as_investment_companies()`, `as_contingency()`, `as_companies()`, `as_temporal()`, `as_definitive()`, and `as_anything()`.

To prevent duplicates when generating many RUTs, call `unique()`. If `iterations` exceeds `max - min`, `make()` returns `Err(GeneratorError::IterationsExceedRange { iterations, possible })`:

```rust
use laracrust_rut::Generator;

let ruts = Generator::default()
    .unique()
    .as_companies()
    .with_iterations(100)
    .make()?;
```

## Serialization

By default, `Rut` formats into text using the _strict_ format, which includes dot thousands separators and a hyphen before the verification digit:

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("51381718")?;
assert_eq!(rut.to_string(), "5.138.171-8");
```

There are three formats available to transform a RUT into a string: `Strict`, `Basic`, and `Raw`.

| Formatting | Example | Description |
|---|---|---|
| `RutFormat::Strict` | `5.138.171-8` | Default option. Formats with dot thousands separators and a hyphen. |
| `RutFormat::Basic` | `5138171-8` | No thousands separator, only the hyphen. |
| `RutFormat::Raw` | `51381718` | No thousands separator or hyphen. |

Use the convenience methods to format in a specific style:

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("5.138.171-8")?;

assert_eq!(rut.format_strict(), "5.138.171-8");
assert_eq!(rut.format_basic(), "5138171-8");
assert_eq!(rut.format_raw(), "51381718");
```

You can also pass a `RutFormat` to `format_with()`, or call `format()` for the active global default:

```rust
use laracrust_rut::{Rut, RutFormat};

let rut = Rut::parse("5.138.171-8")?;

assert_eq!(rut.format(), "5.138.171-8");
assert_eq!(rut.format_with(RutFormat::Strict), "5.138.171-8");
assert_eq!(rut.format_with(RutFormat::Basic), "5138171-8");
assert_eq!(rut.format_with(RutFormat::Raw), "51381718");
```

With Serde, `Rut` serializes to a plain JSON string using `globals::json_format()` (falling back to `globals::default_format()`), and deserializes from either a RUT string in any format or a bare non-negative integer (computing the verification digit via `Rut::from_num`):

```rust
use laracrust_rut::Rut;

let from_str: Rut = serde_json::from_str(r#""18.765.432-7""#)?;
let from_num: Rut = serde_json::from_str("18765432")?;

assert_eq!(from_str, from_num);
assert_eq!(serde_json::to_string(&from_str)?, r#""18.765.432-7""#);
```

> [!TIP]
>
> You can change the global format [in the configuration](#configuration).

## Validating a RUT

Use the included [Validation rules](#validation-rules) to validate RUTs in request inputs.

Outside of HTTP validation, check a `Rut` manually with `is_valid()` or `is_invalid()`:

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("5.138.171-8")?;

if rut.is_valid() {
    println!("The RUT is valid!");
}
```

Calling `validate()` returns `Ok(&Rut)` when valid or `Err(RutError::Invalid)` otherwise:

```rust
use laracrust_rut::{Rut, RutError};

let err = Rut::parse("5.138.171-K")?.validate().unwrap_err();
assert_eq!(err, RutError::Invalid);
```

You can also validate a raw string directly without constructing a `Rut` using `Rut::check()`:

```rust
use laracrust_rut::Rut;

if Rut::check("5.138.171-8") {
    println!("This RUT is valid!");
}
```

## Validation rules

All rules implement `laravel::validation::ValidationRule` and require no registration. Attach them directly inside `#[validate(..)]` on a `#[laravel::input]` struct and validate requests with `request.validate::<T>().await?` (note that `request.parse()` decodes without running declared rules).

> [!IMPORTANT]
>
> Rules are non-implicit, following Laravel Rust conventions: missing, blank, or `None` fields skip the rule. Pair them with `required` (and `bail` to stop on the first failure) when the field is mandatory.

`ValidRut` and `StrictRut` are included in the default `validation` feature. The four database rules (`RutExists`, `RutUnique`, `NumExists`, `NumUnique`) require the `database` feature as well (`features = ["full"]`).

### `ValidRut` rule

Checks that the submitted field parses into a valid RUT within `Rut::MIN..=Rut::MAX` with the right module-11 verification digit. It strips characters outside `[0-9kK]` before checking, and rejects blacklisted dummy RUTs when the blacklist is enabled.

```rust
use laracrust_rut::ValidRut;
use laravel::http::Request;

#[laravel::input]
#[validate(anyone)]
struct StoreUser {
    #[validate(bail, required, ValidRut)]
    rut: String,
}

async fn store(request: Request) -> laravel::Result<String> {
    let input: StoreUser = request.validate().await?;
    Ok(input.rut)
}
```

### `StrictRut` rule

Works like `ValidRut`, but also requires the raw text submission to match `Rut::format_strict()` character for character (dots as thousands separators and a hyphen before the verification digit).

```rust
use laracrust_rut::StrictRut;

#[laravel::input]
#[validate(anyone)]
struct StrictRutInput {
    #[validate(bail, required, StrictRut)]
    rut: String,
}
```

`"14.328.145-0"` passes; `"143281450"` and `"1.4328.145-0"` fail with `"The :attribute must be a properly formatted RUT."`.

### `RutExists` database rule

Requires the `full` feature (`validation` + `database`). Checks that the RUT's number and verification digit exist in the given table and columns on the default connection. The rule validates the RUT first and rejects invalid or blacklisted RUTs without querying the database.

```rust
use laracrust_rut::RutExists;

#[laravel::input]
#[validate(anyone)]
struct LookupUser {
    #[validate(bail, required, RutExists::new("users", "rut_num", "rut_vd"))]
    rut: String,
}
```

> [!TIP]
>
> `RutExists` and `RutUnique` wrap the verification digit column in `UPPER(...)` and bind an uppercase digit, so stored rows match regardless of letter case. Table and column identifiers are validated and driver-quoted before building SQL.

### `NumExists` database rule

Requires the `full` feature. Checks only the numeric column without comparing the verification digit, which takes advantage of an index on `rut_num`. The submitted RUT is still validated before querying.

```rust
use laracrust_rut::NumExists;

#[laravel::input]
#[validate(anyone)]
struct LookupByNum {
    #[validate(bail, required, NumExists::new("users", "rut_num"))]
    rut: String,
}
```

### `RutUnique` database rule

Requires the `full` feature. Ensures no row in the table already holds the submitted RUT number and verification digit. When updating an existing record, call `.ignore(id)` to skip that record's row by its `"id"` column:

```rust
use laracrust_rut::RutUnique;

#[laravel::input]
#[validate(anyone)]
struct RegisterUser {
    #[validate(bail, required, RutUnique::new("users", "rut_num", "rut_vd"))]
    rut: String,
}

#[laravel::input]
#[validate(anyone)]
struct UpdateUser {
    #[validate(bail, required, RutUnique::new("users", "rut_num", "rut_vd").ignore(1))]
    rut: String,
}
```

> [!CAUTION]
>
> Never pass user-controlled request input into `.ignore()`. Only pass a trusted, system-generated record ID (such as the authenticated user's primary key).

### `NumUnique` database rule

Requires the `full` feature. Checks that no row in the table already holds the RUT number, ignoring the verification digit column. Supports `.ignore(id)` to skip an existing row:

```rust
use laracrust_rut::NumUnique;

#[laravel::input]
#[validate(anyone)]
struct RegisterByNum {
    #[validate(bail, required, NumUnique::new("users", "rut_num"))]
    rut: String,
}
```

### Dummy RUTs Blacklist

While developing, you may use dummy RUTs like `11.111.111-1` or `88.888.888-8`. These are mathematically valid, so you can reject them in production by setting `blacklist_dummy_ruts: true` on `RutConfig` in `with_config` (see [Configuration](#configuration)).

With the blacklist enabled, validation rules reject dummy RUTs before hitting the database.

#### Modifying the blacklist

The default list of 23 dummy numbers lives in `laracrust_rut::globals::DEFAULT_DUMMY_NUMS`. Replace, inspect, or restore it at startup using `laracrust_rut::globals`:

```rust
use laracrust_rut::globals;

globals::set_blacklist_enabled(true);
globals::set_dummy_nums([24_000_000, 11_111_111]);

// Restore the default 23 dummy RUT numbers.
globals::reset_dummy_nums();
```

## Models with `#[embed]`

Enable the `database` (or `full`) feature to store `Rut` directly on Laravel Rust models as an embedded value object (`laravel::db::Embed`).

### Migration columns

In PHP, Laragear Rut adds Blueprint macros (`$table->rut()`). In Rust, call `laracrust_rut::database::rut_columns` or `rut_columns_nullable` inside your schema builder closure. Each creates `{prefix}_num` (`integer().unsigned()`) and `{prefix}_vd` (`char().length(1)`):

```rust
use laracrust_rut::database::{rut_columns, rut_columns_nullable};
use laravel::db;

db::default_connection()?
    .schema()
    .create("users", |table| {
        table.id();
        table.string("name");
        rut_columns(table, "rut");             // `rut_num` and `rut_vd`
        rut_columns_nullable(table, "backup"); // nullable `backup_num` and `backup_vd`
    })
    .await?;
```

### Defining a model

Mark a `Rut` field with `#[embed]` on a `#[laravel::model::model]` struct. By default, a field named `rut` maps to `rut_num` and `rut_vd`:

```rust
use laracrust_rut::Rut;
use laravel::model::model;

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    #[embed]
    pub rut: Rut,
}
```

### Querying models

`#[derive(db::Embed)]` generates typed columns (`User::rut.num`, `User::rut.vd`) and whole-value comparisons (`User::rut.eq(&rut)`, `User::rut.ne(&rut)`), replacing PHP's `HasRut` builder macros:

```rust
use laracrust_rut::{Rut, database};
use laravel::model::create;

let rut = Rut::parse("20.490.006-K")?;
let user = create!(User {
    name: "Tester",
    rut: rut.clone(),
})
.await?;

// Whole RUT (both `rut_num` and `rut_vd`).
let found = User::first_where(User::rut.eq(&rut)).await?;

// Number column only.
let by_num = User::query().filter(User::rut.num.eq(rut.num)).get().await?;
let many = User::query()
    .filter(User::rut.num.is_in([rut.num, 6_123_400]))
    .get()
    .await?;

// Category scope helpers over `Column<M, u32>`.
let companies = User::query()
    .filter(database::is_company(User::rut.num))
    .get()
    .await?;
```

Available category helpers in `laracrust_rut::database`:

* `is_person(col)` — below `Rut::INVESTOR_BASE` (`46_000_000`)
* `is_investor(col)` — `46_000_000..47_000_000`
* `is_investment_company(col)` — `47_000_000..48_000_000`
* `is_contingency(col)` — `48_000_000..60_000_000`
* `is_company(col)` — `60_000_000..100_000_000`
* `is_temporal(col)` — at or above `Rut::TEMPORAL_BASE` (`100_000_000`)
* `is_permanent(col)` — below `Rut::TEMPORAL_BASE` (`100_000_000`)

### Multiple RUTs in a model

Add another `#[embed]` field to store additional RUTs on the same model. Each field uses its own name as the column prefix, or overrides it with `#[embed(prefix = "...")]`:

```rust
use laracrust_rut::Rut;
use laravel::model::model;

#[model]
pub struct Document {
    pub id: i64,
    #[embed]
    pub issuer: Rut, // `issuer_num`, `issuer_vd`
    #[embed(prefix = "receiver")]
    pub recipient: Rut, // `receiver_num`, `receiver_vd`
}
```

### In Rust, PHP's Request helper and IDE stubs work differently

* **Request RUT helper**: Instead of a dynamic `$request->rut()` macro, validate a typed `#[laravel::input]` struct with `request.validate::<T>().await?` and parse its field with `Rut::parse(&input.rut)?` (or deserialize a `Rut` field directly via Serde).
* **PhpStorm stubs**: Rust's type system and `rust-analyzer` resolve every generated embed column and method statically, so no stub files are needed.
* **Livewire & Filament**: PHP-only frontend ecosystems with no Rust equivalent; omitted from this port.

## Static RUT

Some RUTs are reserved by the SII (Chilean Internal Revenue Service) for testing, export declarations, or government institutions.

All 12 reserved RUTs are available on [`StaticRut`](src/static_rut.rs):

```rust
use laracrust_rut::StaticRut;

assert_eq!(StaticRut::TaxAuthority.value(), "60.803.000-K");
let sii = StaticRut::TaxAuthority.to_rut();
assert!(sii.is_valid());
```

## Configuration

`RutConfig` is a plain Rust struct registered with `RutConfig::default()` by `RutServiceProvider`. Configuration is code-driven rather than environment-variable-driven. `RutServiceProvider::boot()` applies `RutConfig` to `laracrust_rut::globals` once at boot (running lazily when `app.boot().await` or request handling executes).

Override the full struct in `with_config` using `config.set(...)` (or spread defaults with `..RutConfig::default()`):

```rust
use laracrust_rut::{RutConfig, RutFormat, RutServiceProvider};
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(RutServiceProvider);
    })
    .with_config(|config, _| {
        config.set(RutConfig {
            format: RutFormat::Basic,
            uppercase: true,
            json_format: Some(RutFormat::Raw),
            blacklist_dummy_ruts: false,
        });
    });
```

To adjust a single field while keeping the remaining defaults, mutate the section directly with `section_mut`:

```rust
use laracrust_rut::{RutConfig, RutFormat, RutServiceProvider};
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(RutServiceProvider);
    })
    .with_config(|config, _| {
        config.section_mut::<RutConfig>().format = RutFormat::Basic;
    });
```

| Field | Type | Default | Description |
|---|---|---|---|
| `format` | `RutFormat` | `RutFormat::Strict` | Default string style (`Strict`, `Basic`, or `Raw`) used by `Rut::format()` and `Display`. |
| `uppercase` | `bool` | `true` | Controls whether new `Rut` instances store the `'K'` verification digit in uppercase (`"K"`) or lowercase (`"k"`). |
| `json_format` | `Option<RutFormat>` | `None` | Optional Serde serialization override. When `Some`, Serde uses this format while `Display` continues to use `format`; when `None`, Serde falls back to `format`. |
| `blacklist_dummy_ruts` | `bool` | `false` | When `true`, validation rules reject dummy RUTs in `laracrust_rut::globals::dummy_nums()`. |

> [!TIP]
>
> `uppercase` does not affect database validation rules: `RutExists` and `RutUnique` compare verification digits case-insensitively with `UPPER(...)`.

## Worker compatibility

- There are no singletons using a stale application instance.
- There are no singletons using a stale config instance.
- There are no singletons using a stale request instance.
- `Rut` globals are only written once at boot time from config (by `RutServiceProvider`).

There should be no problems using this package across workers and queue jobs.

## Laravel Boost compatibility

This package includes Laravel Boost AI Guidelines for your agents. Also included are the following AI Skills:

- Eloquent Integration
- Generation (Seeding and Testing)
- Validation

The files ship at the same paths as the PHP package, updated to the shipped Rust API:

* `resources/boost/guidelines/core.md`
* `resources/boost/skills/validation/SKILL.md`
* `resources/boost/skills/generation/SKILL.md`
* `resources/boost/skills/eloquent/SKILL.md`

> [!NOTE]
>
> `laravel-rust` 0.7 does not yet include a package Boost consumer command (equivalent to `php artisan boost:update`). These files are pickup-ready for when framework support lands and are usable directly by AI coding agents reading this repository today.

## Deviations from PHP

This port follows Laravel Rust idioms where they diverge from PHP Laravel. The table below tracks each intentional API difference and the user-facing Illuminate traceability matrix:

| Area | PHP (`laragear/rut`) | Rust (`laracrust-rut`) | Reason |
|---|---|---|---|
| `Rut.vd` storage type | `string` (1 char) | `pub vd: String` (1 char); `char` in `new`, `verify_digit_of`, `split` | `laravel::db::Value` / `Decode` has no `char` column type and `db::Embed` maps fields 1:1 |
| `database` Cargo feature | Implicit via Laravel DB | `laravel-rust/database-sqlite` | Bare `laravel-rust/database` is a compile error by design without a driver feature |
| Configuration | Published `config/rut.php` reading `env()` | Code-set `RutConfig` struct registered by `RutServiceProvider`, overridden in `with_config` | Configuration is code-set via `config.set(RutConfig { .. })` or `config.section_mut::<RutConfig>()`, not environment-driven, mirroring the Spatie pattern |
| Validation rule implicitness | `rut` rules run on empty values | Non-implicit (`ValidRut`, `StrictRut`); pair with `required` | Follows Laravel Rust `ValidationRule` default (`implicit() == false`) |
| Validation entry point | `$request->validate([...])` | `request.validate::<T>().await?` on `#[laravel::input]` | `request.parse()` decodes without running declared rules |
| Database validation rules | Always registered via `Rule::rutExists` / string rules | `RutExists`, `RutUnique`, `NumExists`, `NumUnique` structs behind `#[cfg(feature = "database")]` | `laravel::db` requires a driver feature; rules validate and quote identifiers locally (`db::identifier` is `pub(crate)`) |
| Translations | Publishable `lang/` files | Fixed English messages | The crate ships fixed English messages and does not use Laravel's translations yet |
| `Generator` entry & collection | `Facades\Generator` returning `Collection` | `Generator::default()` value builder returning `Vec<Rut>` | No Facades or `Collection` wrapper in Laravel Rust |
| `Generator::make` & errors | `make($n)` throws `LogicException` on any narrow range; `between` allows large ints; 1-value `unique()` can hang | `with_iterations(n)` + `make()`; `IterationsExceedRange` only with `unique()`; `between` clamps to `0..=u32::MAX`; 1-value `unique()` errors cleanly | Eliminates hangs and `u32` truncation while preserving error text |
| `is_temporal` lower bound | `RutScope::whereRutIsTemporal` uses `COMPANY_BASE` (quirk) | `Rut::is_temporal()` and `database::is_temporal()` use `Rut::TEMPORAL_BASE` (`100_000_000`) | Matches documented SII boundary and exact complement of `is_permanent()` |
| Custom JSON format callback | `Rut::$jsonFormat = fn (Rut $r) => ...` | `Option<RutFormat>` via `RutConfig::json_format` / `globals::set_json_format` | Static closures avoid global type erasure; wrap `Rut` for custom JSON shapes |
| Model integration | `HasRut` trait + 28 builder macros, `CastRut`, `RutAttribute` | `#[derive(db::Embed)]` typed columns (`User::rut.num`, `User::rut.eq(&rut)`), `database::is_*` helpers, repeated `#[embed(prefix = "...")]` | Dissolved into native Laravel Rust `db::Embed` and typed query columns |
| Blueprint & Request macros | `$table->rut()`, `$request->rut()` | `database::rut_columns` / `rut_columns_nullable`, typed `#[laravel::input]` + `Rut::parse` | Dissolved into Rust functions and typed request inputs |
| Exceptions | `InvalidRutException` / `EmptyRutException` | `RutError::{Invalid, Empty { chars }}` | Converts into `laravel::Error` via `?` |
| PHP-only integrations | Livewire `RutSynth`, Filament `RutInput`/`RutColumn`, PhpStorm stubs, PHP `serialize()` | Dropped | No Rust equivalent |

## Security

If you discover any security-related issues, please email darkghosthunter@gmail.com instead of using the issue tracker.

# License

This specific package version is licensed under the terms of the [MIT License](LICENSE), at the time of publishing.

[Laravel](https://laravel.com) is a Trademark of [Taylor Otwell](https://github.com/TaylorOtwell/). Copyright © 2011–2026 Laravel LLC.
