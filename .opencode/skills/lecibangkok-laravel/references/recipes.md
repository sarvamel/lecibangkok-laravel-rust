# Recipes

Task recipes for `lecibangkok-laravel` `0.1.2` (commit `63f4d0c`). Each snippet assumes the
providers from [installation.md](../../../../docs/installation.md) are registered and that an
outlet, register, staff contact, and open shift already exist.

Context used below:

```rust
struct Sale {
    outlet_id: i64,
    register_id: i64,
    shift_id: i64,
    outlet_key: String,
}

let cashier = lecibangkok_laravel::Cashier::new();
```

## 1. Open a draft order

```rust
use lecibangkok_laravel::{Cashier, NewOrder};
use nanasmadu_laravel::Channel;

let order = Cashier::new()
    .open(
        NewOrder::new(sale.outlet_id, sale.register_id, sale.shift_id, Channel::DineIn, "IDR")
            .notes("window seat"),
    )
    .await?;

assert_eq!(order.status, lecibangkok_laravel::OrderStatus::Draft);
```

The shift must be open, belong to the register, and the register must belong to the outlet
([`src/services/cashier/mod.rs:145-180`](../../../../src/services/cashier/mod.rs#L145-L180)).
The order key is generated from the current millisecond and a process counter
([`src/services/cashier/open.rs:12-20`](../../../../src/services/cashier/open.rs#L12-L20)).

## 2. Attach a customer or member

```rust
let order = cashier
    .open(
        NewOrder::new(sale.outlet_id, sale.register_id, sale.shift_id, Channel::DineIn, "IDR")
            .customer(contact_id)
            .member(member_id),
    )
    .await?;
```

The IDs are stored as plain `bigint` values with no foreign key. A member ID enables loyalty
earning when the rate is positive ([`src/services/cashier/pay.rs:186-213`](../../../../src/services/cashier/pay.rs#L186-L213)).

## 3. Add a stocked line

```rust
use lecibangkok_laravel::AddLine;

let line = cashier.add_line(order.id, AddLine::new(item_id, 2)).await?;

assert_eq!(line.quantity, 2);
assert_eq!(line.line_subtotal, line.unit_price * 2);
```

The price comes from `Catalog::resolve_priced(product.id, variant_id, Some(outlet_key), channel)`
([`src/services/cashier/add_line.rs:54-65`](../../../../src/services/cashier/add_line.rs#L54-L65)).
The stored currency must equal the order currency.

## 4. Add a variant

```rust
let line = cashier
    .add_line(order.id, AddLine::new(item_id, 1).variant(variant_id))
    .await?;
```

A missing, inactive, or foreign variant returns `VariantNotFound`; the service does not accept a
variant that belongs to another product
([`src/services/cashier/add_line.rs:43-51`](../../../../src/services/cashier/add_line.rs#L43-L51)).

## 5. Add modifiers

```rust
let line = cashier
    .add_line(
        order.id,
        AddLine::new(item_id, 1)
            .modifiers([extra_shot_id, oat_milk_id])
            .notes("no sugar"),
    )
    .await?;
```

Each modifier row stores `quantity: 1` and the catalogue `price_delta`
([`src/services/cashier/add_line.rs:125-134`](../../../../src/services/cashier/add_line.rs#L125-L134)).
The same modifier can be passed twice and is stored twice. A negative delta reduces the subtotal
with no lower bound.

## 6. Add a prepared line and pin its recipe

```rust
let line = cashier.add_line(order.id, AddLine::new(prepared_item_id, 1)).await?;

assert!(line.recipe_id.is_some());
```

For a `Prepared` product, the service calls `Recipes::require(item_id, variant_id, now)` and
stores the recipe version on the line ([`src/services/cashier/add_line.rs:94-98`](../../../../src/services/cashier/add_line.rs#L94-L98)).
A later activation does not change the pinned version.

## 7. Apply a coupon

```rust
use nanasmuda_laravel::Redeemer;

let applied = cashier
    .apply_coupon(order.id, "save10", Some(Redeemer::new("user", user_id)))
    .await?;

assert_eq!(applied.code, "SAVE10");
```

The code is trimmed and uppercased. Applying a second code revokes the first redemption and
marks the first discount row revoked, so a draft carries one coupon
([`src/services/cashier/apply_coupon.rs:56-65`](../../../../src/services/cashier/apply_coupon.rs#L56-L65)).
With no redeemer, the fallback is class `order` with the order ID.

## 8. Recompute totals

```rust
let totals = cashier.totals(order.id).await?;

assert_eq!(
    totals.grand_total,
    totals.subtotal - totals.discount_total + totals.service_total + totals.tax_total
);
```

`totals` writes the allocations and the order row, without a transaction or order lock
([`src/services/cashier/find.rs:9-13`](../../../../src/services/cashier/find.rs#L9-L13)). Call it
when no concurrent write is expected.

## 9. Confirm without reservation

```rust
let order = cashier.confirm(order.id, "confirm-1").await?;

assert_eq!(order.status, lecibangkok_laravel::OrderStatus::Confirmed);
```

The key is trimmed, 1 to 150 bytes, and contains no whitespace. A second confirm returns the
order unchanged ([`src/services/cashier/confirm.rs:22-27`](../../../../src/services/cashier/confirm.rs#L22-L27)).
An empty order returns `EmptyOrder`.

## 10. Claim stock at confirmation

```rust
use lecibangkok_laravel::{Cashier, ReservationMode};

let cashier = Cashier::with_reservation(ReservationMode::Claim);
let order = cashier.confirm(order.id, "confirm-1").await?;
```

The claim owner is `order:<order key>` and the window is `hold_seconds`, at least one second
([`src/services/cashier/confirm.rs:49-75`](../../../../src/services/cashier/confirm.rs#L49-L75)).
A stocked line claims `line.quantity`; a prepared line claims the exploded ingredients; a service
line claims nothing.

## 11. Take an exact cash payment

```rust
use lecibangkok_laravel::{Payment, PaymentMethodInput};

let payment = cashier
    .pay(
        order.id,
        Payment::new(PaymentMethodInput::Cash, 25_000, "IDR").idempotency_key("pay-1"),
    )
    .await?;

assert_eq!(payment.status, lecibangkok_laravel::PaymentStatus::Captured);
```

When captured payments reach `grand_total`, the order becomes `paid`, `change_total` is the
excess, and `OrderPaid` is dispatched after the commit
([`src/services/cashier/pay.rs:106-153`](../../../../src/services/cashier/pay.rs#L106-L153)).

## 12. Take a cash overpayment

```rust
let payment = cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 30_000, "IDR"))
    .await?;

let order = cashier.find_order(order.id).await?.expect("order");
assert_eq!(order.change_total, 5_000);
```

Cash may exceed the remaining amount. The whole amount is one `sale` cash movement, and change
is not a movement ([`src/services/cashier/pay.rs:96-104`](../../../../src/services/cashier/pay.rs#L96-L104)).

## 13. Split a payment

```rust
cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 10_000, "IDR"))
    .await?;
cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Card, 15_000, "IDR"))
    .await?;
```

The order stays `confirmed` until the captured total reaches `grand_total`
([`src/services/cashier/pay.rs:64-142`](../../../../src/services/cashier/pay.rs#L64-L142)).
A non-cash amount above the remainder returns `Overpayment`.

## 14. Fulfill a stocked order

```rust
let result = cashier.fulfill(order.id, "fulfill-1").await?;

assert_eq!(result.order.status, lecibangkok_laravel::OrderStatus::Fulfilled);
```

Each active stocked line writes one `Ledger::apply` movement of `-line.quantity`, kind `sale`,
at `outlet:<outlet key>` ([`src/services/cashier/fulfill.rs:67-80`](../../../../src/services/cashier/fulfill.rs#L67-L80)).
The item `ledger_key` must exist.

## 15. Fulfill a prepared order

```rust
let result = cashier.fulfill(order.id, "fulfill-1").await?;

assert_eq!(result.fulfillments.len(), 1);
```

The kitchen key is `lecibangkok:<order key>:<line id>`
([`src/services/cashier/mod.rs:207-210`](../../../../src/services/cashier/mod.rs#L207-L210)).
The kitchen package explodes the pinned recipe and moves the ingredients. A line without a
recipe returns `MissingRecipe`.

## 16. Read the order state

```rust
let order = cashier.find_order(order.id).await?.expect("order");
let lines = cashier.order_lines(order.id).await?;
let payments = cashier.payments(order.id).await?;
let events = cashier.events(order.id).await?;
```

All reads except `totals` are side-effect free
([`src/services/cashier/find.rs:15-90`](../../../../src/services/cashier/find.rs#L15-L90)). Use
`find_order_by_key` with the exact key; it does not trim.

## 17. List a shift for closing

```rust
let orders = cashier.orders_for_shift(sale.shift_id).await?;

let paid: i64 = orders
    .iter()
    .filter(|order| order.status == lecibangkok_laravel::OrderStatus::Fulfilled)
    .map(|order| order.grand_total)
    .sum();
```

`orders_for_shift` returns every order of the shift in write order and changes nothing
([`src/services/cashier/find.rs:25-35`](../../../../src/services/cashier/find.rs#L25-L35)).
The shift close itself belongs to `jeruknipis`.

## 18. Void before fulfillment

```rust
let order = cashier.void(order.id, "customer left").await?;

assert_eq!(order.status, lecibangkok_laravel::OrderStatus::Void);
```

Void releases claims, revokes the active coupon, marks each captured cash payment `void`, writes
a negative cash movement for it, and clears `paid_total` and `change_total`
([`src/services/cashier/void.rs:40-89`](../../../../src/services/cashier/void.rs#L40-L89)).
Earned loyalty points are not reversed.

## 19. Refund one line

```rust
use lecibangkok_laravel::Refund;

let refund = cashier
    .refund(
        order.id,
        Refund::new("one drink returned")
            .lines([line_id])
            .idempotency_key("refund-1"),
    )
    .await?;

assert_eq!(refund.status, lecibangkok_laravel::RefundStatus::Done);
```

The line becomes `refunded`. A fulfilled stocked line returns its quantity to the ledger; a
fulfilled prepared line reverses its kitchen fulfillment
([`src/services/cashier/refund.rs:122-129`](../../../../src/services/cashier/refund.rs#L122-L129),
[`src/services/cashier/refund.rs:250-287`](../../../../src/services/cashier/refund.rs#L250-L287)).

## 20. Refund every line

```rust
let refund = cashier
    .refund(order.id, Refund::new("full return").idempotency_key("refund-full"))
    .await?;

let order = cashier.find_order(order.id).await?.expect("order");
assert_eq!(order.status, lecibangkok_laravel::OrderStatus::Refunded);
```

With no line list, every active line is selected. When no active line remains, the active coupon
is revoked and earned points are redeemed back. The status becomes `refunded` even when the
refunded amount is below `paid_total`
([`src/services/cashier/refund.rs:137-167`](../../../../src/services/cashier/refund.rs#L137-L167)).

## 21. Refund a specific amount

```rust
let refund = cashier
    .refund(
        order.id,
        Refund::new("partial goodwill")
            .lines([line_id])
            .amount(5_000)
            .method(lecibangkok_laravel::PaymentMethodInput::Card),
    )
    .await?;
```

The amount must be positive and at most `paid_total - refunded_total`
([`src/services/cashier/refund.rs:63-84`](../../../../src/services/cashier/refund.rs#L63-L84)).
An explicit method wins over the linked payment method; with neither, the refund is cash.

## 22. Retry a payment

```rust
let first = cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 25_000, "IDR").idempotency_key("pay-1"))
    .await?;
let again = cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 25_000, "IDR").idempotency_key("pay-1"))
    .await?;

assert_eq!(first.id, again.id);
```

The key lookup is global and runs before the currency and status checks
([`src/services/cashier/pay.rs:38-62`](../../../../src/services/cashier/pay.rs#L38-L62)). Use keys
unique across the application and at most 191 bytes for the column.

## 23. Retry a refund

```rust
let first = cashier
    .refund(order.id, Refund::new("cold").idempotency_key("refund-1"))
    .await?;
let again = cashier
    .refund(order.id, Refund::new("cold").idempotency_key("refund-1"))
    .await?;

assert_eq!(first.id, again.id);
```

A repeated key returns the stored refund without a second cash movement. The lookup is global
and runs before the status check ([`src/services/cashier/refund.rs:42-61`](../../../../src/services/cashier/refund.rs#L42-L61)).

## 24. Handle short stock at confirmation

```rust
use lecibangkok_laravel::{Cashier, ReservationMode};

let cashier = Cashier::with_reservation(ReservationMode::Claim);

match cashier.confirm(order.id, "confirm-1").await {
    Ok(order) => { /* claimed */ }
    Err(lecibangkok_laravel::LeciError::Ledger(error)) => {
        // The order is still draft; seed stock, then retry.
    }
    Err(error) => return Err(error.into()),
}
```

The claim and the status update run in one transaction, so a `Ledger` failure rolls the
confirmation back ([`src/services/cashier/confirm.rs:49-93`](../../../../src/services/cashier/confirm.rs#L49-L93)).

## 25. Seed stock in a test

```rust
use jambubiji_laravel::{ApplyStock, Ledger};

Ledger::new()
    .apply(
        ApplyStock::new("stock:latte", "outlet:kemang", 20, "receipt")
            .idempotency_key("seed:latte:kemang"),
    )
    .await?;
```

The location is `outlet:<outlet key>`, the same format the cashier uses for sale and refund
movements ([`src/support/location.rs:1-3`](../../../../src/support/location.rs#L1-L3)).

## 26. One sale end to end

```rust
let order = cashier
    .open(NewOrder::new(sale.outlet_id, sale.register_id, sale.shift_id, Channel::DineIn, "IDR"))
    .await?;
let line = cashier.add_line(order.id, AddLine::new(item_id, 2)).await?;
cashier.confirm(order.id, "confirm-1").await?;
cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 50_000, "IDR").idempotency_key("pay-1"))
    .await?;
cashier.fulfill(order.id, "fulfill-1").await?;
cashier
    .refund(order.id, Refund::new("one returned").lines([line.id]).idempotency_key("refund-1"))
    .await?;

let order = cashier.find_order(order.id).await?.expect("order");
assert_eq!(order.status, lecibangkok_laravel::OrderStatus::PartiallyRefunded);
```

The full sequence is exercised by `tests/cashier.rs` with 17 integration tests at commit
`63f4d0c`.
