# lecibangkok-laravel-rust

Orders, order lines, payments, refunds, discounts, and the cashier flow for
[Laravel for Rust](https://crates.io/crates/laravel-rust). One sale moves from `draft` to
`confirmed`, `paid`, and `fulfilled`, and can then be voided or refunded. The package writes its
own seven tables and calls the owner packages for the catalogue, stock, kitchen, coupons,
loyalty outlets, and cash.

- Crate: `lecibangkok-laravel` (library `lecibangkok_laravel`)
- Provider: `LecibangkokServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Version: `0.1.2` at commit `63f4d0c`, no git tag

## What it owns

| Table | Row | Meaning |
| --- | --- | --- |
| `lecibangkok_orders` | `Order` | One sale at one register, with its status, totals, and timestamps |
| `lecibangkok_order_lines` | `OrderLine` | One product line with quantity, price, allocations, and line status |
| `lecibangkok_line_modifiers` | `LineModifier` | One modifier chosen for a line and its price delta |
| `lecibangkok_payments` | `OrderPayment` | One captured, voided, or refunded payment |
| `lecibangkok_refunds` | `OrderRefund` | One refund with amount, reason, method, and idempotency key |
| `lecibangkok_order_discounts` | `OrderDiscount` | One coupon redemption applied to an order |
| `lecibangkok_order_events` | `OrderEvent` | One state change with an optional JSON payload |

Schema: [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs`](database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs).

The package does not own products, prices, variants, modifiers, outlets, registers, shifts,
staff, stock balances, kitchen fulfillments, coupons, or loyalty points. It reads those through
their packages and writes only the rows listed above, plus one stock movement or kitchen record
per affected line.

## What it does not do

- It does not create an outlet, register, shift, product, price, recipe, stock, or coupon.
- It does not calculate a price. `Catalog::resolve_priced` resolves the base price and currency.
- It does not convert a stocked line quantity to another unit. A stocked line consumes
  `line.quantity` base units from the item's ledger key
  ([`src/services/cashier/fulfill.rs:67-80`](src/services/cashier/fulfill.rs#L67-L80)).
- It does not write an HTTP route, an auth rule, or a UI.
- It does not settle a shift or close the drawer. That belongs to `jeruknipis-laravel`.
- It does not refund a card or QRIS payment through a provider. It records the refund row and a
  cash movement only when the refund method is cash.

## Install

The package depends on ten owner packages ([`Cargo.toml:41-55`](Cargo.toml#L41-L55)):

| Dependency | Used for |
| --- | --- |
| `laravel-rust` 0.3.0 | Application, database, events, models |
| `nanasmadu-laravel` 0.1.2 | Items, products, variants, modifiers, prices, channels |
| `pisangambon-laravel` 0.1.0 | Recipe resolution and explosion |
| `manggagedong-laravel` 0.1.2 | Kitchen fulfillment and reversal |
| `dukupalembang-laravel` 0.1.0 | Money, currency, basis point math, allocation |
| `sawomatang-laravel` 0.1.0 | Units used by recipe explosion |
| `salakbali-laravel` 0.1.0 | Contacts, read through the outlet package |
| `markisaungu-laravel` 0.1.0 | Loyalty earn and redeem |
| `jeruknipis-laravel` 0.1.0 | Outlets, registers, shifts, cash movements |
| `jambubiji-laravel` 0.1.0 | Stock ledger, claims, balances |
| `nanasmuda-laravel` 0.1.3 | Coupons, redemptions, revocations |

```toml
[dependencies]
lecibangkok-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Register every provider whose table the cashier touches, then `LecibangkokServiceProvider`.
The integration tests use this order ([`tests/common/mod.rs:21-33`](tests/common/mod.rs#L21-L33)):

```rust
use laravel::Application;
use lecibangkok_laravel::LecibangkokServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        // Dukupalembang, Sawomatang, Salakbali, Nanasmadu, Pisangambon,
        // Manggagedong, Jeruknipis, Markisaungu, Jambubiji, Nanasmuda ...
        providers.add(LecibangkokServiceProvider);
    })
    .create();
```

The provider adds the package migration directory and calls `discover`
([`src/provider.rs:4-14`](src/provider.rs#L4-L14)). Run the application migrations after
registration. The package does not choose a database driver; the application enables one on its
own `laravel-rust` dependency.

## Quick start

Open an outlet and a shift, create a stocked product, and sell it.

```rust
use jambubiji_laravel::{ApplyStock, Ledger};
use jeruknipis_laravel::{NewOutlet, NewRegister, OpenShift, Outlets};
use lecibangkok_laravel::{AddLine, Cashier, NewOrder, Payment, PaymentMethodInput};
use nanasmadu_laravel::{Catalog, Channel, NewItem, NewPrice, NewProduct, StockMode};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn first_sale() -> Result<(), Box<dyn std::error::Error>> {
    let outlets = Outlets::new();
    let outlet = outlets
        .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
        .await?;
    let register = outlets
        .open_register(outlet.id, NewRegister::new("front", "Front"))
        .await?;
    let staff = Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await?;
    let shift = outlets
        .open_shift(OpenShift::new("shift-1", outlet.id, register.id, staff.id, 100_000))
        .await?;

    let item = Catalog::new()
        .create_item(NewItem::product("latte", "Latte", "pcs").ledger_key("stock:latte"))
        .await?;
    let product = Catalog::new()
        .create_product(NewProduct::new(item.id, "Drinks", StockMode::Stocked))
        .await?;
    Catalog::new()
        .set_price(NewPrice::new(product.id, Channel::DineIn, 25_000, "IDR"))
        .await?;

    Ledger::new()
        .apply(ApplyStock::new(
            "stock:latte",
            format!("outlet:{}", outlet.key),
            20,
            "receipt",
        ))
        .await?;

    let cashier = Cashier::new();
    let order = cashier
        .open(NewOrder::new(
            outlet.id,
            register.id,
            shift.id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;

    cashier.add_line(order.id, AddLine::new(item.id, 2)).await?;
    cashier.confirm(order.id, "confirm-1").await?;
    cashier
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 50_000, "IDR"))
        .await?;

    let result = cashier.fulfill(order.id, "fulfill-1").await?;
    assert_eq!(result.order.grand_total, 50_000);
    assert_eq!(result.order.status, lecibangkok_laravel::OrderStatus::Fulfilled);

    Ok(())
}
```

Prices are in integer minor units. A currency with exponent zero, such as IDR, stores rupiah;
a currency with exponent two stores cents. The package never converts a decimal amount.

## Lifecycle

| From | Method | To | Notes |
| --- | --- | --- | --- |
| none | `open` | `draft` | Requires an open shift on the register |
| `draft` | `add_line` | `draft` | Recomputes totals after the insert |
| `draft` | `apply_coupon` | `draft` | Revokes the previous active coupon |
| `draft` | `confirm` | `confirmed` | Optionally claims stock; repeating returns the order |
| `confirmed` | `pay` | `confirmed` or `paid` | A full payment moves to `paid` |
| `paid` | `fulfill` | `fulfilled` | Writes kitchen records or stock movements |
| `draft`, `confirmed`, `paid` | `void` | `void` | Releases holds, revokes a coupon, returns captured cash |
| `paid`, `fulfilled`, `partially_refunded` | `refund` | `partially_refunded` or `refunded` | Reverses selected lines |

Every transition writes one `lecibangkok_order_events` row. `void` and `refunded` are final in
practice: no method accepts those states again. A second `void` on a `void` order returns it
unchanged ([`src/services/cashier/void.rs:21-26`](src/services/cashier/void.rs#L21-L26)). A
second `confirm` on a confirmed order returns it unchanged
([`src/services/cashier/confirm.rs:22-27`](src/services/cashier/confirm.rs#L22-L27)).

## Totals

`recalculate` recomputes every active line and the order
([`src/services/cashier/mod.rs:226-322`](src/services/cashier/mod.rs#L226-L322)):

1. `subtotal` is the sum of `line_subtotal` over active lines.
2. The active coupon amount becomes `discount_total`, allocated across lines by
   `line_subtotal` through `dukupalembang`.
3. A service charge applies only when `Product::service_chargeable` is true, at the outlet
   `service_charge_bps`, rounded half up.
4. Tax applies only when `Product::taxable` is true, at the outlet `tax_rate_bps`, on the line
   subtotal minus discount plus service.
5. `line_total = line_subtotal - line_discount + line_service + line_tax`.
6. `grand_total = subtotal - discount_total + service_total + tax_total + rounding_total`, and
   `rounding_total` is always zero.
7. `change_total = max(0, paid_total - grand_total)`.

All arithmetic is checked. An overflow returns `InvalidAmount`.

## Payments

`pay` requires a `confirmed` order and a matching currency
([`src/services/cashier/pay.rs:34-62`](src/services/cashier/pay.rs#L34-L62)). Cash may exceed
the remaining amount; the difference becomes change. Any other method that exceeds the
remaining amount returns `Overpayment`.

A cash payment writes one `CashMovementKind::Sale` row for the full amount, including the part
that becomes change ([`src/services/cashier/pay.rs:96-104`](src/services/cashier/pay.rs#L96-L104)).
The change itself is not written as a cash movement. A drawer reconciliation therefore sees the
tendered amount, not the net amount.

When captured payments reach `grand_total`, the order becomes `paid` and earns loyalty points
for `member_id` at `points_per_100_minor`. The default rate is zero, which disables earning
([`src/support/types/cashier_config.rs:5-21`](src/support/types/cashier_config.rs#L5-L21)).

## Reservation and fulfillment

`Cashier::new()` uses `ReservationMode::None`: confirmation does not hold stock, and stock
moves at fulfillment. `Cashier::with_reservation(ReservationMode::Claim)` claims the required
quantity for each ledger item at confirmation, owned by `order:<key>` and held for
`hold_seconds` (default 900) ([`src/services/cashier/confirm.rs:49-75`](src/services/cashier/confirm.rs#L49-L75)).

`fulfill` requires `paid`. It releases every open claim owned by the order first, then:

| Stock mode | Action |
| --- | --- |
| `Service` | Nothing |
| `Prepared` | `Kitchen::fulfill` explodes the pinned recipe and moves ingredients |
| `Stocked` | One `Ledger::apply` movement of `-line.quantity`, kind `sale` |

The kitchen key is `lecibangkok:<order key>:<line id>`
([`src/services/cashier/mod.rs:207-210`](src/services/cashier/mod.rs#L207-L210)). Repeating
`fulfill` on a fulfilled order returns the stored kitchen records without moving stock again
([`src/services/cashier/fulfill.rs:26-30`](src/services/cashier/fulfill.rs#L26-L30)).

## Void and refund

`void` works before `fulfilled`. It releases claims, revokes the active coupon, writes a
`CashMovementKind::Refund` row for each captured cash payment, marks every captured payment
`void`, clears `paid_total` and `change_total`, and sets `voided_at`
([`src/services/cashier/void.rs:40-89`](src/services/cashier/void.rs#L40-L89)). No stock moves
because fulfillment has not consumed any.

`refund` works on `paid`, `fulfilled`, or `partially_refunded`. It selects the requested active
lines or all active lines, takes the amount from the request or from the selected line totals,
and rejects an amount above `paid_total - refunded`. Each selected line becomes `refunded`.
After fulfillment, a prepared line reverses its kitchen fulfillment and a stocked line returns
its quantity to the ledger. A full refund revokes the active coupon and reverses the earned
points ([`src/services/cashier/refund.rs:19-198`](src/services/cashier/refund.rs#L19-L198)).

A refund before fulfillment does not touch stock because no stock left the store. An explicit
refund method wins; otherwise the linked payment method is used when `payment_id` is set;
otherwise the refund is cash. Only a cash refund writes a cash movement.

## Events

| Event | Dispatched when | After |
| --- | --- | --- |
| `OrderPaid` | The payment reaches `grand_total` | Commit |
| `OrderFulfilled` | The order becomes `fulfilled` | Commit |
| `OrderRefunded` | A new refund row is written | Commit |

An idempotent repeat does not dispatch a second event
([`src/services/cashier/pay.rs:149-155`](src/services/cashier/pay.rs#L149-L155),
[`src/services/cashier/fulfill.rs:103-111`](src/services/cashier/fulfill.rs#L103-L111),
[`src/services/cashier/refund.rs:184-194`](src/services/cashier/refund.rs#L184-L194)). A
listener error surfaces after the write has committed.

## Things to know

- **Idempotency keys are global, not per order.** `pay` and `refund` look up the key without an
  order filter ([`src/services/cashier/pay.rs:38-45`](src/services/cashier/pay.rs#L38-L45),
  [`src/services/cashier/refund.rs:42-49`](src/services/cashier/refund.rs#L42-L49)). Reusing a
  key returns the existing row, even when it belongs to another order. The payment lookup also
  runs before the currency and status checks, so a repeated key returns the stored payment even
  when its order is now void or refunded
  ([`src/services/cashier/pay.rs:38-62`](src/services/cashier/pay.rs#L38-L62)).
- **Idempotency keys allow 255 bytes, the columns allow 191.** `normalize_optional` accepts up
  to 255 bytes ([`src/support/normalize_optional.rs:3-20`](src/support/normalize_optional.rs#L3-L20)),
  while `idempotency_key` columns are `varchar(191)`
  ([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).
  A long key can reach the database and fail as `Database`.
- **A cash overpayment is recorded in full.** Change is not a cash movement, so the drawer
  total is higher than the net sale until the change is recorded elsewhere.
- **A refund does not mark a payment `refunded`.** `PaymentStatus::Refunded` is never written.
  A refund row is the record of the reversal.
- **`void` does not reverse loyalty points.** Points earned by a paid order remain after the
  void. `refund` reverses them only when every active line is refunded.
- **`refund` can leave a line refunded and the order status `refunded` below a full payout.**
  The status ignores the amount when `remaining_active == 0`
  ([`src/services/cashier/refund.rs:160-167`](src/services/cashier/refund.rs#L160-L167)).
- **`totals` writes outside a transaction.** The public method calls `recalculate` directly
  ([`src/services/cashier/find.rs:11-13`](src/services/cashier/find.rs#L11-L13)), which reads the
  order without a lock and updates rows. Concurrent writes can interleave.
- **`release_claims` releases at most 100 claims.** The query sets `limit(100)`
  ([`src/services/cashier/mod.rs:212-224`](src/services/cashier/mod.rs#L212-L224)). An order
  with more than 100 held claims leaves the rest held.
- **Prepared requirements ignore line modifiers.** `requirements` explodes the recipe with an
  empty modifier list ([`src/services/cashier/mod.rs:339-350`](src/services/cashier/mod.rs#L339-L350)).
- **`DuplicateKey` and `InsufficientStock` are never constructed.** Both variants are public but
  no path returns them. A duplicate key or a short balance surfaces as a database or ledger
  error.
- **`open` does not check that the outlet and register are active.** It checks the shift exists,
  matches the register, and is open ([`src/services/cashier/mod.rs:145-180`](src/services/cashier/mod.rs#L145-L180)).
- **The order currency is not checked against the outlet currency.** Prices must match the
  order currency, and the outlet currency is only used for default rates.
- **`rounding_total` is always zero and `points_redeemed` is never written.** Both columns are
  reserved.

## API surface

| Group | Items |
| --- | --- |
| Service | `Cashier` with `new`, `with_config`, `with_reservation`, `config` |
| Write methods | `open`, `add_line`, `apply_coupon`, `confirm`, `pay`, `fulfill`, `void`, `refund` |
| Read methods | `totals`, `find_order`, `find_order_by_key`, `orders_for_shift`, `order_lines`, `line_modifiers`, `payments`, `refunds`, `discounts`, `events`, `fulfillments` |
| Inputs | `NewOrder`, `AddLine`, `Payment`, `Refund`, `CashierConfig`, `ReservationMode` |
| Values | `OrderTotals`, `FulfillmentResult`, `AppliedDiscount` (re-exported by Nanasmuda) |
| Errors | `LeciError`, `LeciResult` |
| Events | `OrderPaid`, `OrderFulfilled`, `OrderRefunded` |
| Models | `Order`, `OrderLine`, `LineModifier`, `OrderPayment`, `OrderRefund`, `OrderDiscount`, `OrderEvent` |

The crate root re-exports the public surface ([`src/lib.rs:26-37`](src/lib.rs#L26-L37)).

## Compatibility

The package builds on SQLite, PostgreSQL, and MySQL through `laravel-rust` features. CI runs the
suite on SQLite, PostgreSQL 18, and MySQL 8.4, then checks the playground, the 1.99 MSRV, docs,
and `cargo publish --dry-run` ([`.github/workflows/ci.yml:19-164`](.github/workflows/ci.yml#L19-L164)).
See [docs/compatibility.md](docs/compatibility.md) for the dependency matrix, locked versions,
and the drift list.

## Tests

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

At `63f4d0c`, the suite has 17 integration tests in `tests/cashier.rs` and one doctest in
`src/lib.rs`. Each test starts from a fresh database through `refresh_database`
([`tests/common/mod.rs:34-57`](tests/common/mod.rs#L34-L57)).

## Documentation

- [Introduction](docs/introduction.md) explains the model and the boundaries.
- [Installation](docs/installation.md) covers dependencies, providers, migrations, and a first
  run.
- [Usage](docs/usage.md) walks through every operation and one complete sale.
- [Architecture](docs/architecture.md) covers the schema, write paths, locks, and error
  boundary.
- [Errors](docs/errors.md) lists all 35 variants and recovery.
- [Compatibility](docs/compatibility.md) records versions, CI, and drift.
- The usage skill lives in `.opencode/skills/lecibangkok-laravel/`.

The package is MIT licensed.
