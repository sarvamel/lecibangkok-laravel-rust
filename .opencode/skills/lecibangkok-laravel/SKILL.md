---
name: lecibangkok-laravel
description: Use when adding point-of-sale orders to a Laravel for Rust application with lecibangkok-laravel 0.1.2: open a draft order, add lines with variants and modifiers, apply a coupon, confirm, take payments, fulfill through stock and kitchen, void, or refund part of an order.
---

# lecibangkok-laravel usage

Package `lecibangkok-laravel` `0.1.2` (commit `63f4d0c`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must run a point-of-sale order
lifecycle. The package supplies `Cashier`, `CashierConfig`, `ReservationMode`, `NewOrder`,
`AddLine`, `Payment`, `PaymentMethodInput`, `Refund`, `OrderTotals`, `FulfillmentResult`, the
seven models (`Order`, `OrderLine`, `LineModifier`, `OrderPayment`, `OrderRefund`,
`OrderDiscount`, `OrderEvent`), the three after-commit events (`OrderPaid`, `OrderFulfilled`,
`OrderRefunded`), and `LeciError`.

Do not use it for catalogue management, price rules, coupon definitions, recipe definitions,
stock balances, kitchen definitions, loyalty balances, or shift close. Those belong to
`nanasmadu`, `nanasmuda`, `pisangambon`, `jambubiji`, `manggagedong`, `markisaungu`, and
`jeruknipis`; this package calls them inside its own transactions.

## 2. Fast path

1. Add `lecibangkok-laravel = "0.1"` and one `laravel-rust` driver feature.
2. Register the owner providers first, then `LecibangkokServiceProvider`
   (`tests/common/mod.rs:21-33`).
3. Open a draft order with `NewOrder::new(outlet_id, register_id, shift_id, channel, currency)`.
4. Add lines with `AddLine::new(item_id, quantity)`, optionally `.variant(id)` and
   `.modifiers([...])`.
5. Optionally apply a coupon with `apply_coupon(order_id, code, Some(Redeemer::new(class, id)))`.
6. Confirm with `confirm(order_id, key)`; use `ReservationMode::Claim` to hold stock.
7. Take payments with `pay(order_id, Payment::new(method, amount, currency))`.
8. Fulfill with `fulfill(order_id, key)`, then `void` or `refund` when needed.

```rust,no_run
use lecibangkok_laravel::{
    AddLine, Cashier, NewOrder, Payment, PaymentMethodInput,
};
use nanasmadu_laravel::Channel;

async fn sell(outlet_id: i64, register_id: i64, shift_id: i64, item_id: i64) -> laravel::Result<()> {
    let cashier = Cashier::new();

    let order = cashier
        .open(NewOrder::new(outlet_id, register_id, shift_id, Channel::DineIn, "IDR"))
        .await?;
    cashier.add_line(order.id, AddLine::new(item_id, 2)).await?;
    cashier.confirm(order.id, "confirm-1").await?;
    cashier
        .pay(
            order.id,
            Payment::new(PaymentMethodInput::Cash, 50_000, "IDR").idempotency_key("pay-1"),
        )
        .await?;
    cashier.fulfill(order.id, "fulfill-1").await?;

    Ok(())
}
```

## 3. Non-negotiable rules

- `confirm` and `fulfill` keys are trimmed, 1 to 150 bytes, and contain no whitespace
  ([`src/support/normalize_key.rs:5-15`](../../../src/support/normalize_key.rs#L5-L15)).
- A reason is trimmed, 1 to 255 bytes. Notes and references are trimmed and empty becomes `None`
  ([`src/support/normalize_text.rs:5-15`](../../../src/support/normalize_text.rs#L5-L15),
  [`src/support/normalize_optional.rs:5-20`](../../../src/support/normalize_optional.rs#L5-L20)).
- Quantities and amounts are positive; a payment or refund of zero is rejected
  ([`src/support/positive.rs:3-9`](../../../src/support/positive.rs#L3-L9),
  [`src/support/amount.rs:3-9`](../../../src/support/amount.rs#L3-L9)).
- The order currency must be three ASCII uppercase letters and must match the price, modifier,
  and payment currency ([`src/support/normalize_currency.rs:5-12`](../../../src/support/normalize_currency.rs#L5-L12)).
- The order is `draft` until `confirm`, `confirmed` until captured payments reach `grand_total`,
  then `paid`; `fulfill` moves it to `fulfilled`.
- Cash may exceed the remaining amount and the excess becomes `change_total`. A non-cash payment
  above the remainder returns `Overpayment`
  ([`src/services/cashier/pay.rs:64-104`](../../../src/services/cashier/pay.rs#L64-L104)).
- `fulfill` requires `paid` and writes one `-quantity` stock movement per stocked line at
  `outlet:<outlet key>` ([`src/services/cashier/fulfill.rs:67-80`](../../../src/services/cashier/fulfill.rs#L67-L80)).
- `void` accepts any order that is not fulfilled, refunded, or partially refunded; `refund`
  accepts `paid`, `fulfilled`, or `partially_refunded`.
- A refund line must be active. With no `lines`, every active line is refunded. With no `amount`,
  the selected line totals are used ([`src/services/cashier/refund.rs:63-84`](../../../src/services/cashier/refund.rs#L63-L84)).
- The refund method is the explicit `method`, then the linked payment method, then cash
  ([`src/services/cashier/refund.rs:86-105`](../../../src/services/cashier/refund.rs#L86-L105)).
- `pay` and `refund` are idempotent only with a key, and the key is looked up before the currency
  and status checks ([`src/services/cashier/pay.rs:38-62`](../../../src/services/cashier/pay.rs#L38-L62),
  [`src/services/cashier/refund.rs:42-61`](../../../src/services/cashier/refund.rs#L42-L61)).
- `pay`, `fulfill`, and `refund` dispatch their event after the transaction commits. A listener
  failure follows a durable write
  ([`src/services/cashier/pay.rs:149-155`](../../../src/services/cashier/pay.rs#L149-L155)).

## 4. Footguns

- **Idempotency keys are global.** A key reused on another order returns the earlier payment or
  refund. A repeated key also returns the stored row when its order is now void or refunded
  ([`src/services/cashier/pay.rs:38-62`](../../../src/services/cashier/pay.rs#L38-L62)).
- **The key column is 191 bytes, the normalizer allows 255.** A key over 191 bytes passes
  validation and fails as `Database`
  ([`src/support/normalize_optional.rs:3-20`](../../../src/support/normalize_optional.rs#L3-L20),
  [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).
- **`totals` writes outside a transaction.** It recomputes line allocations and the order row
  without a lock ([`src/services/cashier/find.rs:9-13`](../../../src/services/cashier/find.rs#L9-L13)).
  Do not call it concurrently with a write.
- **`rounding_total` is always zero.** The column and field are reserved
  ([`src/services/cashier/mod.rs:294-297`](../../../src/services/cashier/mod.rs#L294-L297)).
- **`points_redeemed` is never written.** Only `points_earned` is stored
  ([`src/models/order.rs:93-95`](../../../src/models/order.rs#L93-L95)).
- **`release_claims` releases at most 100 held claims.** A larger set leaves claims held
  ([`src/services/cashier/mod.rs:212-224`](../../../src/services/cashier/mod.rs#L212-L224)).
- **Prepared requirements ignore modifiers.** A modifier that changes ingredients is not in the
  claim quantity ([`src/services/cashier/mod.rs:339-350`](../../../src/services/cashier/mod.rs#L339-L350)).
- **`open` does not check outlet or register active flags, nor the outlet currency.**
  ([`src/services/cashier/mod.rs:145-180`](../../../src/services/cashier/mod.rs#L145-L180)).
- **`void` does not reverse loyalty points.** Points from a paid then voided order remain
  ([`src/services/cashier/void.rs:40-89`](../../../src/services/cashier/void.rs#L40-L89)).
- **`refund` reverses points only when every active line is refunded.** A partial refund keeps
  the earned points ([`src/services/cashier/refund.rs:137-148`](../../../src/services/cashier/refund.rs#L137-L148)).
- **`OrderStatus::Refunded` can arrive below `paid_total`.** It is set when no active line
  remains or the refunded total reaches the paid total
  ([`src/services/cashier/refund.rs:160-167`](../../../src/services/cashier/refund.rs#L160-L167)).
- **`PaymentStatus::Refunded` is never written.** A refunded payment stays `captured`; the
  refund row is the record ([`src/models/order_payment.rs:41-61`](../../../src/models/order_payment.rs#L41-L61)).
- **Cash change is not a cash movement.** The full tendered amount is one `sale` movement, so
  the drawer total exceeds the net sale
  ([`src/services/cashier/pay.rs:96-104`](../../../src/services/cashier/pay.rs#L96-L104)).
- **The order key is process-local.** It is `{millis:013x}{counter:04x}` from a static counter
  ([`src/services/cashier/open.rs:12-20`](../../../src/services/cashier/open.rs#L12-L20)).
- **`DuplicateKey` and `InsufficientStock` are never constructed.** A duplicate surfaces as
  `Database`; a short balance surfaces as `Ledger`
  ([`src/error.rs:35-40`](../../../src/error.rs#L35-L40),
  [`src/error.rs:125-134`](../../../src/error.rs#L125-L134)).

## 5. Reference map

| Need | File |
| --- | --- |
| Exact models, inputs, methods, owner calls | [references/api.md](references/api.md) |
| Task recipes and a complete sale | [references/recipes.md](references/recipes.md) |
| Error contract, pitfalls, retry matrix | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Write paths, locks, schema, event boundary | [references/internals.md](references/internals.md) |
| Versions, features, database, drift | [references/compatibility.md](references/compatibility.md) |
| Coverage ledger, evidence, probes, decisions | [references/evidence.md](references/evidence.md) |

Package docs:

- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)

## 6. Verification

Run from the package root:

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `63f4d0c` on 2026-12-14: 17 integration tests and 1 doctest pass, and fmt and
clippy are clean. The harness uses SQLite in memory unless `TEST_DATABASE_URL` is set
([`tests/common/mod.rs:36-51`](../../../tests/common/mod.rs#L36-L51)).

Before claiming a consumer integration works, assert four values: the order reaches
`fulfilled`, `paid_total` equals `grand_total`, one `lecibangkok_orders` row exists for the
shift, and a refund changes the order status and writes one refund row.
