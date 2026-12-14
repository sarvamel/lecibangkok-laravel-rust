# Installation

This page installs `lecibangkok-laravel` `0.1.2` in a Laravel for Rust `0.3.0` application,
registers the providers the cashier reads through, runs the migrations, and verifies the
integration with one sale.

## Requirements

| Requirement | Value |
| --- | --- |
| Rust | 1.99 or newer, edition 2024 |
| Framework | `laravel-rust` 0.3.0 |
| Package | `lecibangkok-laravel` 0.1.2 |
| Database | SQLite, PostgreSQL, or MySQL |
| Owner packages | `nanasmadu-laravel` 0.1.2, `pisangambon-laravel` 0.1.0, `manggagedong-laravel` 0.1.2, `dukupalembang-laravel` 0.1.0, `sawomatang-laravel` 0.1.0, `salakbali-laravel` 0.1.0, `markisaungu-laravel` 0.1.0, `jeruknipis-laravel` 0.1.0, `jambubiji-laravel` 0.1.0, `nanasmuda-laravel` 0.1.3 |

The manifest declares `edition = "2024"` and `rust-version = "1.99"`
([`Cargo.toml:1-5`](../Cargo.toml#L1-L5)). CI runs a dedicated MSRV check on Rust 1.99.0
([`.github/workflows/ci.yml:137-153`](../.github/workflows/ci.yml#L137-L153)).

## Dependencies

```toml
[dependencies]
lecibangkok-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-postgres"] }
```

The package pulls its owner packages transitively, so an application normally lists only
`lecibangkok-laravel` and its `laravel-rust` driver. The direct dependencies are declared at
[`Cargo.toml:41-55`](../Cargo.toml#L41-L55):

| Crate | Version | Role |
| --- | --- | --- |
| `laravel-rust` | 0.3.0 | Application, database, events, models |
| `serde`, `serde_json` | 1 | Event and event payload serialization |
| `thiserror` | 2 | Error derive |
| `nanasmadu-laravel` | 0.1.2 | Catalogue and prices |
| `pisangambon-laravel` | 0.1.0 | Recipes |
| `manggagedong-laravel` | 0.1.2 | Kitchen |
| `dukupalembang-laravel` | 0.1.0 | Money and allocation |
| `sawomatang-laravel` | 0.1.0 | Units |
| `salakbali-laravel` | 0.1.0 | Contacts |
| `markisaungu-laravel` | 0.1.0 | Loyalty |
| `jeruknipis-laravel` | 0.1.0 | Outlets, shifts, cash |
| `jambubiji-laravel` | 0.1.0 | Stock ledger |
| `nanasmuda-laravel` | 0.1.3 | Coupons |

The `sqlite`, `postgres`, and `mysql` features only forward to the matching `laravel-rust`
driver feature ([`Cargo.toml:57-62`](../Cargo.toml#L57-L62)). They exist so the crate builds on
its own for `cargo publish` and docs.rs. An application chooses its driver on its own
`laravel-rust` dependency.

## Providers

The cashier reads and writes through ten owner packages. Register every provider whose table
the cashier touches, then `LecibangkokServiceProvider`. The integration harness uses this order
([`tests/common/mod.rs:18-34`](../tests/common/mod.rs#L18-L34)):

```rust
use laravel::Application;
use lecibangkok_laravel::LecibangkokServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(dukupalembang_laravel::DukupalembangServiceProvider);
        providers.add(sawomatang_laravel::SawomatangServiceProvider);
        providers.add(salakbali_laravel::SalakbaliServiceProvider);
        providers.add(nanasmadu_laravel::NanasmaduServiceProvider);
        providers.add(pisangambon_laravel::PisangambonServiceProvider);
        providers.add(manggagedong_laravel::ManggagedongServiceProvider);
        providers.add(jeruknipis_laravel::JeruknipisServiceProvider);
        providers.add(markisaungu_laravel::MarkisaunguServiceProvider);
        providers.add(jambubiji_laravel::JambubijiServiceProvider);
        providers.add(nanasmuda_laravel::NanasmudaServiceProvider);
        providers.add(LecibangkokServiceProvider);
    })
    .create();
```

The order is not enforced by the package. It matches the test harness and keeps a provider that
depends on an earlier one after it. The Lecibangkok provider adds its own migration directory
and calls `discover` ([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). It does not register
the owner providers for you.

The playground registers only `LecibangkokServiceProvider`
([`playground/src/app.rs:6-16`](../playground/src/app.rs#L6-L16)). That is enough to boot the
application and run the package migrations, but a real sale also needs the owner providers and
their migrations.

## Migrations

The package embeds `database/migrations` at build time through `laravel::db::migrations!`
([`src/provider.rs:4-4`](../src/provider.rs#L4-L4)). `build.rs` asks Cargo to rebuild when the
directory changes ([`build.rs:3-7`](../build.rs#L3-L7)).

Run the application migration command after the providers are registered. With the playground
binary:

```sh
cargo run -p playground -- migrate
```

In an application binary the command is the one the application exposes, for example
`cargo run -- migrate`. The package has no migration command of its own.

The migration creates seven tables
([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:5-153`](../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L5-L153)):

| Table | Foreign keys |
| --- | --- |
| `lecibangkok_orders` | None |
| `lecibangkok_order_lines` | `order_id` to orders, cascade on delete |
| `lecibangkok_line_modifiers` | `line_id` to lines, cascade on delete |
| `lecibangkok_payments` | `order_id` to orders, cascade on delete |
| `lecibangkok_refunds` | `order_id` to orders, cascade on delete |
| `lecibangkok_order_discounts` | `order_id` to orders, cascade on delete |
| `lecibangkok_order_events` | `order_id` to orders, cascade on delete |

There is no foreign key to an owner table. An outlet, product, variant, modifier, recipe,
payment, coupon, or member ID is a plain `bigint`, so the package does not need the owner
migration order.

## Database connection

The package does not read a connection string. The application configures `DB_CONNECTION` and
`DATABASE_URL`, and enables one driver feature. The tests use SQLite memory unless
`TEST_DATABASE_URL` is set ([`tests/common/mod.rs:36-51`](../tests/common/mod.rs#L36-L51)).
`justfile` runs the same suite against PostgreSQL and MySQL with Docker
([`justfile:12-20`](../justfile#L12-L20)).

## First run

The shortest integration check is one stocked sale through the public API. The complete program
is in the README. The steps are:

1. Create an outlet, register, staff contact, and open shift through `jeruknipis` and
   `salakbali`.
2. Create an item, product, and dine-in price through `nanasmadu`, with a ledger key on the item.
3. Seed stock through `jambubiji`.
4. Open, add a line, confirm, pay, and fulfill through `Cashier`.
5. Assert the order status is `Fulfilled` and the line total is the expected amount.

A test version uses the harness:

```rust
#[laravel::test(app = common::create)]
async fn a_first_sale_works(_app: laravel::Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = cashier()
        .open(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;

    cashier().add_line(order.id, AddLine::new(item, 2)).await?;
    cashier().confirm(order.id, "confirm-1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
        .await?;
    let result = cashier().fulfill(order.id, "fulfill-1").await?;

    assert_eq!(result.order.status, OrderStatus::Fulfilled);
    Ok(())
}
```

Run the package suite from the package root:

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
```

At `63f4d0c`, this is 17 integration tests and one doctest.

## Troubleshooting

| Symptom | Cause | Fix |
| --- | --- | --- |
| `Table ... does not exist` on `open` | The package or owner migrations did not run | Run the application migration command with every provider registered |
| `ProductNotFound` on `add_line` | The ID is not an item with a product row | Create the product for that item through `nanasmadu` |
| `VariantNotFound` on `add_line` | The variant is missing, inactive, or belongs to another product | Use a variant of the product and activate it |
| `ModifierNotFound` on `add_line` | The modifier is missing or inactive | Use an active modifier |
| `OutletNotFound` on `open` | The outlet ID does not exist | Create the outlet through `jeruknipis` first |
| `ShiftClosed` on `open` | The shift is closed | Open a new shift |
| `CurrencyMismatch` on `add_line` | The resolved price or modifier currency differs from the order | Use one currency for the order, price, and modifiers |
| `Ledger(...)` on `fulfill` | Stock is short or the item has no ledger key | Seed stock and set the item `ledger_key` |
| `Kitchen(...)` on `fulfill` | The recipe is missing, inactive, or an ingredient has no ledger key | Activate the recipe and set ingredient ledger keys |
| `Database` with a long idempotency key | The key exceeds the `varchar(191)` column | Keep idempotency keys at 191 bytes or less |

The full error contract is in [errors.md](errors.md).
