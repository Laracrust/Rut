---
name: laracrust-rut-generation
description: "Use this skill when generating mock or fake Chilean RUTs for database seeders, tests, or fixtures. Do not use in HTTP handlers or jobs unless the user explicitly requires it."
---

Generate mathematically valid, randomized Chilean RUTs directly with `laracrust_rut::Generator` (there is no Facade in Rust; `Generator` is a `Copy` immutable builder).

## Generate a Random RUT

Use `Generator::default().make_one()` to create a single random `Rut`:

```rust
use laracrust_rut::Generator;

let rut = Generator::default().make_one();
```

For targeted RUT generation (`as_people`, `as_investors`, `as_investment_companies`, `as_contingency`, `as_companies`, `as_temporal`, `as_definitive`, or `as_anything`), chain the category builder before `make_one()` or `with_iterations(n).make()` (which returns `Result<Vec<Rut>, GeneratorError>`, defaulting to 15 RUTs):

```rust
use laracrust_rut::Generator;

// Generate one company RUT (`60_000_000..100_000_000`).
let company_rut = Generator::default().as_companies().make_one();

// Generate 100 natural person RUTs (`100_000..46_000_000`).
let people_ruts = Generator::default()
    .as_people()
    .with_iterations(100)
    .make()?;
```

Constrain generated RUTs to a custom inclusive numeric range with `between(min, max)`:

```rust
use laracrust_rut::Generator;

let ruts = Generator::default()
    .between(10_000_000, 30_000_000)
    .with_iterations(500)
    .make()?;
```

Use `unique()` when inserting into columns with `UNIQUE` or `PRIMARY KEY` constraints so `make()` never repeats a RUT number. If `iterations` exceeds `max - min`, `make()` returns `Err(GeneratorError::IterationsExceedRange { iterations, possible })`:

```rust
use laracrust_rut::Generator;

let ruts = Generator::default()
    .unique()
    .with_iterations(100)
    .make()?;
```

## In Test Fixtures and Seeders

Construct a `Rut` with `Generator::default()` when seeding models via `laravel::model::create!`:

```rust
use laracrust_rut::Generator;
use laravel::model::create;

let user = create!(User {
    name: "Jane Doe",
    rut: Generator::default().as_people().make_one(),
})
.await?;
```
