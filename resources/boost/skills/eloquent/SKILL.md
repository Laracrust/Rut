---
name: laracrust-rut-eloquent
description: "Use this skill when creating database migrations for Laravel Rust models that store one or more Chilean RUTs, or when querying those models by RUT. Do not use outside database models."
---

Enable the `database` (or `full`) feature of `laracrust-rut` so `Rut` derives `laravel::db::Embed`. A `#[embed]` field stores `Rut` across two columns (`{prefix}_num` and `{prefix}_vd`) and generates typed query columns automatically.

## Set Up Migrations with RUT

- Use `laracrust_rut::database::rut_columns(table, prefix)` to add `{prefix}_num` (`integer().unsigned()`) and `{prefix}_vd` (`char().length(1)`).
- Use `laracrust_rut::database::rut_columns_nullable(table, prefix)` when both columns must be nullable.
- Use distinct prefixes when a table stores multiple RUTs (for example, `"issuer"`, `"receiver"`, `"parent"`).
- If you need an explicit index or primary key on the number column, define the columns directly with `table.integer("..._num").unsigned()` and `table.char("..._vd").length(1)`.

```rust
use laracrust_rut::database::{rut_columns, rut_columns_nullable};
use laravel::db;

db::default_connection()?
    .schema()
    .create("users", |table| {
        table.id();
        table.string("name");

        // Adds `rut_num` and `rut_vd`.
        rut_columns(table, "rut");

        // Adds nullable `parent_num` and `parent_vd`.
        rut_columns_nullable(table, "parent");
    })
    .await?;
```

## Set Up a Model with `#[embed]`

Use `#[laravel::model::model]` (or `use laravel::model::model;` with `#[model]`) and mark the `Rut` field with `#[embed]`. A field named `rut` maps to `rut_num` and `rut_vd` by default.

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

### Querying Models by RUT

The `db::Embed` derive generates typed columns (`User::rut.num`, `User::rut.vd`) and whole-value filters (`User::rut.eq(&rut)`, `User::rut.ne(&rut)`). Category scope helpers in `laracrust_rut::database` (`is_person`, `is_investor`, `is_investment_company`, `is_contingency`, `is_company`, `is_temporal`, `is_permanent`) accept `Column<M, u32>` and return `laravel::db::Condition`.

```rust
use laracrust_rut::{Rut, database};

let rut = Rut::parse("15.518.258-K")?;

// Find the first user matching the exact RUT (`rut_num` and `rut_vd`).
let user = User::first_where(User::rut.eq(&rut)).await?;

// Filter by the number column alone.
let same_num = User::query()
    .filter(User::rut.num.eq(rut.num))
    .get()
    .await?;

// Filter by RUT category using scope helpers.
let people = User::query()
    .filter(database::is_person(User::rut.num))
    .get()
    .await?;

let companies = User::query()
    .filter(database::is_company(User::rut.num))
    .get()
    .await?;
```

### Multiple RUTs in a Model

Add additional `#[embed]` fields to the same model. Each field uses its own name as the column prefix, or overrides the prefix with `#[embed(prefix = "...")]`:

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
