---
name: laracrust-rut-validation
description: "Use this skill when validating or checking Chilean RUTs in Laravel Rust input structs, HTTP handlers, or APIs."
---

## Validate a RUT in a Request Input

Validate RUT inputs by attaching `ValidRut` or `StrictRut` inside `#[validate(..)]` on a `#[laravel::input]` struct, and validate the request with `request.validate::<T>().await?` (do not use `request.parse()`, which skips declared rules).

Rules are non-implicit in Laravel Rust: missing, blank, or `None` fields skip the rule. Always pair with `required` (and `bail` to stop on the first error) when the field is mandatory.

```rust
use laracrust_rut::{StrictRut, ValidRut};
use laravel::http::Request;

#[laravel::input]
#[validate(anyone)]
struct StoreUser {
    #[validate(bail, required, ValidRut)]
    rut: String,
}

#[laravel::input]
#[validate(anyone)]
struct StrictInput {
    #[validate(bail, required, StrictRut)]
    rut: String,
}

async fn save(request: Request) -> laravel::Result<String> {
    let input: StoreUser = request.validate().await?;
    Ok(input.rut)
}
```

To check if a RUT exists or is unique in the database (requires the `full` or `validation` + `database` features), use `RutExists`, `RutUnique`, `NumExists`, and `NumUnique`. Pass the table and column names explicitly; `RutExists` and `RutUnique` compare the verification digit column case-insensitively with `UPPER(...)`.

```rust
use laracrust_rut::{NumExists, NumUnique, RutExists, RutUnique};

#[laravel::input]
#[validate(anyone)]
struct LookupAssistant {
    #[validate(bail, required, RutExists::new("assistants", "rut_num", "rut_vd"))]
    assistant_rut: String,
}

#[laravel::input]
#[validate(anyone)]
struct UpdateUser {
    // Pass only a trusted, system-generated record ID into `.ignore()`.
    #[validate(bail, required, RutUnique::new("users", "rut_num", "rut_vd").ignore(1))]
    rut: String,
}

#[laravel::input]
#[validate(anyone)]
struct CheckNumOnly {
    #[validate(bail, required, NumExists::new("users", "rut_num"))]
    existing_rut: String,
    #[validate(bail, required, NumUnique::new("users", "rut_num"))]
    new_rut: String,
}
```

## Validate a String or `Rut` Instance

Use `Rut::check(&str)` to test whether a raw string is a valid Chilean RUT without allocating an error:

```rust
use laracrust_rut::Rut;

if Rut::check("22.222.222-2") {
    // The RUT is valid and you can proceed.
}
```

On a parsed `Rut` instance, use `is_valid()`, `is_invalid()`, or `validate()` (returning `Result<&Rut, RutError>`):

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("22.222.222-2")?;

if rut.is_valid() {
    // The RUT is valid and you can proceed.
}
```

### Type Validation

Use the `is_*()` predicate methods on a `Rut` instance to check its SII number range:

- `is_person()` (`< 46_000_000`)
- `is_investor()` (`46_000_000..47_000_000`)
- `is_investment_company()` (`47_000_000..48_000_000`)
- `is_contingency()` (`48_000_000..60_000_000`)
- `is_company()` (`60_000_000..100_000_000`)
- `is_temporal()` (`>= 100_000_000`)
- `is_permanent()` (`< 100_000_000`)

```rust
use laracrust_rut::Rut;

let rut = Rut::parse("76.987.654-3")?;

if rut.is_person() {
    // Natural person RUT.
}
```
