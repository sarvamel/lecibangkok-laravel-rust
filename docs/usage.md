# Usage

This page walks through every cashier operation in `lecibangkok-laravel` `0.1.2`, then runs one
sale from opening to a partial refund. Every example targets `laravel-rust` 0.3.0 and assumes
the providers from [installation.md](installation.md) are registered.

The examples assume these values exist:

- an open outlet, register, and shift;
- a staff contact;
- a product with an item, a dine-in price, and either stock or an active recipe;
- for coupon examples, a coupon created through `nanasmuda`.

## Open an order

`open` validates the register and shift, generates a stable order key, and stores a `draft`
order.

```rust
use lecibangkok_laravel::{Cashier, NewOrder};
use nanasmadu_laravel::Channel;

let cashier = Cashier::new();

let order = cashier
    .open(
        NewOrder::new(outlet_id, register_id, shift_id, Channel::DineIn, "IDR")
            .customer(customer_contact_id)
            .member(member_id)
            .notes("window seat"),
    )
    .await?;

assert_eq!(order.status, lecibangkok_laravel::OrderStatus::Draft);
assert_eq!(order.currency, "IDR");
```

`NewOrder::new` sets the outlet, register, shift, channel, and currency. `customer`, `member`,
and `notes` are optional builders ([`src/support/types/new_order.rs:24-56`](../src/support/types/new_order.rs#L24-L56)).

Order of checks ([`src/services/cashier/open.rs:24-81`](../src/services/cashier/open.rs#L24-L81)):

1. The currency is trimmed and validated by `dukupalembang`.
2. Notes are trimmed to at most 255 bytes; an empty string becomes `None`.
3. The order key is generated from the current millisecond and a process counter.
4. The outlet exists, the register exists and belongs to the outlet, the shift exists, belongs
   to the register and outlet, and is open.
5. The order row is inserted and one `opened` event is written.

The order key is `{millis:013x}{counter:04x}`, so it is unique within one process and ordered by
time ([`src/services/cashier/open.rs:12-20`](../src/services/cashier/open.rs#L12-L20)). Two
processes can still produce the same key in the same millisecond; the unique index then returns
a database error, not `DuplicateKey`.

`open` does not check that the outlet or register is active. It also does not compare the order
currency with the outlet currency.

## Add a line

`add_line` resolves the price, pins a recipe for prepared products, stores the line, stores one
row per selected modifier, and recomputes the totals.

```rust
use lecibangkok_laravel::AddLine;

let line = cashier
    .add_line(
        order.id,
        AddLine::new(item_id, 2)
            .variant(variant_id)
            .modifiers([modifier_id])
            .notes("no sugar"),
    )
    .await?;

assert_eq!(line.quantity, 2);
assert_eq!(line.status, lecibangkok_laravel::LineStatus::Active);
```

Only a `draft` order accepts a line. The method then checks the product is active, the variant
belongs to the product and is active, and every modifier is active and uses the order currency.
The base price comes from `Catalog::resolve_priced(product.id, variant_id, outlet_key, channel)`
([`src/services/cashier/add_line.rs:54-65`](../src/services/cashier/add_line.rs#L54-L65)).

The line subtotal is `(base_price + sum(modifier price_delta)) * quantity`
([`src/services/cashier/add_line.rs:100-105`](../src/services/cashier/add_line.rs#L100-L105)).
There is no lower bound on a modifier delta, so a large negative modifier can produce a negative
line subtotal.

For a `Prepared` product, `add_line` calls `Recipes::require(item_id, variant_id, now)` and
stores the recipe ID on the line ([`src/services/cashier/add_line.rs:94-98`](../src/services/cashier/add_line.rs#L94-L98)).
The recipe is pinned at this moment. A later recipe activation does not change this line.

A modifier row stores `quantity: 1` and the price delta
([`src/services/cashier/add_line.rs:125-133`](../src/services/cashier/add_line.rs#L125-L133)).
The same modifier ID can be passed twice and is stored twice.

## Apply a coupon

`apply_coupon` redeems a code against the active subtotal and stores one discount row.

```rust
use nanasmuda_laravel::Redeemer;

let applied = cashier
    .apply_coupon(order.id, "save10", Some(Redeemer::new("user", user_id)))
    .await?;

assert_eq!(applied.discount, 1_000);
```

The code is trimmed and uppercased. An empty code returns `InvalidValue`. Only a `draft` order
is accepted, and an order with no positive subtotal returns `EmptyOrder`
([`src/services/cashier/apply_coupon.rs:16-54`](../src/services/cashier/apply_coupon.rs#L16-L54)).

When an active discount already exists, the method revokes its redemption and marks it revoked
before redeeming the new code, so a draft carries at most one coupon
([`src/services/cashier/apply_coupon.rs:58-65`](../src/services/cashier/apply_coupon.rs#L58-L65)).
If no redeemer is supplied, the fallback is class `order` with the order ID.

The returned `AppliedDiscount` comes from `nanasmuda`. The stored `OrderDiscount` keeps the
coupon ID, normalized code, discount amount, currency, and redemption ID
([`src/services/cashier/apply_coupon.rs:76-86`](../src/services/cashier/apply_coupon.rs#L76-L86)).

## Recompute totals

`totals` recalculates and returns the current totals.

```rust
let totals = cashier.totals(order.id).await?;
assert_eq!(totals.subtotal, 50_000);
assert_eq!(totals.grand_total, 49_000);
```

The calculation is described in the README. The allocation uses the largest remainder, so a
rounding unit goes to the line with the largest remainder and ties go to the earlier line
([`src/services/cashier/mod.rs:243-249`](../src/services/cashier/mod.rs#L243-L249)).
`rounding_total` is always zero.

`totals` writes the line allocations and the order row. It does not open a transaction and does
not lock the order ([`src/services/cashier/find.rs:9-13`](../src/services/cashier/find.rs#L9-L13)).
Use it as a read when no concurrent write is expected.

## Confirm

`confirm` moves a draft to `confirmed`, optionally claims stock, and writes one event.

```rust
let confirmed = cashier.confirm(order.id, "confirm-1").await?;
assert_eq!(confirmed.status, lecibangkok_laravel::OrderStatus::Confirmed);
```

The idempotency key is trimmed and must be 1 to 150 bytes with no whitespace
([`src/support/normalize_key.rs:3-15`](../src/support/normalize_key.rs#L3-L15)). The key is
recorded in the event payload and in ledger claim keys; it is not stored on the order.

A second call on a `confirmed` order returns it unchanged. Any status other than `draft` or
`confirmed` returns `InvalidStatus`. An order with no active line returns `EmptyOrder`
([`src/services/cashier/confirm.rs:22-45`](../src/services/cashier/confirm.rs#L22-L45)).

With `ReservationMode::Claim`, confirmation aggregates the base quantity per ledger item and
claims each one:

```rust
use lecibangkok_laravel::{Cashier, ReservationMode};

let cashier = Cashier::with_reservation(ReservationMode::Claim);
```

The claim owner is `order:<order key>`, the start is now, and the end is now plus
`hold_seconds`, with a minimum of one second
([`src/services/cashier/confirm.rs:49-75`](../src/services/cashier/confirm.rs#L49-L75)). A
stocked line claims `line.quantity`; a prepared line claims the exploded ingredients. A service
line claims nothing.

The claim idempotency key is `lecibangkok:claim:{order key}:{idempotency key}`. With the maximum
150-byte key this stays below the ledger limit of 191 bytes.

## Pay

`pay` captures one payment against a confirmed order.

```rust
use lecibangkok_laravel::{Payment, PaymentMethodInput};

let payment = cashier
    .pay(
        order.id,
        Payment::new(PaymentMethodInput::Cash, 50_000, "IDR")
            .reference("drawer-1")
            .idempotency_key("pay-1"),
    )
    .await?;

assert_eq!(payment.status, lecibangkok_laravel::PaymentStatus::Captured);
```

The amount must be positive and the currency must match the order. The order must be
`confirmed`. The remaining amount is `grand_total - captured_total`
([`src/services/cashier/pay.rs:47-81`](../src/services/cashier/pay.rs#L47-L81)).

| Condition | Result |
| --- | --- |
| Amount at most remaining, any method | Stored as `captured` |
| Amount above remaining, cash | Stored in full; the excess becomes change |
| Amount above remaining, any other method | `Overpayment` |
| Remaining is zero or negative | `InvalidStatus` |

A cash payment writes one `sale` cash movement for the full amount, including the part that
becomes change ([`src/services/cashier/pay.rs:96-104`](../src/services/cashier/pay.rs#L96-L104)).
Change is not a separate cash movement.

When the captured total reaches `grand_total`, the order becomes `paid`, `change_total` is the
excess, and loyalty points are awarded when the order has a member and the rate is positive
([`src/services/cashier/pay.rs:106-139`](../src/services/cashier/pay.rs#L106-L139)). The rate is
`points_per_100_minor`; points are `(grand_total / 100) * rate`.

`OrderPaid` is dispatched after the transaction commits.

### Payment retries

An idempotency key returns the existing payment without writing a second row or a second cash
movement ([`src/services/cashier/pay.rs:38-45`](../src/services/cashier/pay.rs#L38-L45)).

The lookup is global, not per order. Reusing a key from another order returns that payment. It
also runs before the currency and status checks, so a repeated key returns the stored payment
even when its order is now void or refunded. Keep keys unique across the application, and keep
them at 191 bytes or less. The normalizer allows 255 bytes, but the column is `varchar(191)`
([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:83-100`](../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L83-L100)).

## Fulfill

`fulfill` hands a paid order to the customer and moves the stock it consumed.

```rust
let result = cashier.fulfill(order.id, "fulfill-1").await?;
assert_eq!(result.order.status, lecibangkok_laravel::OrderStatus::Fulfilled);
assert_eq!(result.fulfillments.len(), 1);
```

The order must be `paid`. A second call on a fulfilled order returns the existing kitchen
records without moving stock again
([`src/services/cashier/fulfill.rs:26-39`](../src/services/cashier/fulfill.rs#L26-L39)).

Before the lines, the method releases every open claim owned by `order:<order key>`. It then
handles each active line by stock mode ([`src/services/cashier/fulfill.rs:41-82`](../src/services/cashier/fulfill.rs#L41-L82)):

| Mode | Effect |
| --- | --- |
| `Service` | Nothing |
| `Prepared` | `Kitchen::fulfill` with key `lecibangkok:<order key>:<line id>` |
| `Stocked` | `Ledger::apply` with `-line.quantity`, kind `sale` |

The kitchen call explodes the pinned recipe and moves the ingredients itself. The ledger call
uses the item `ledger_key` and the location `outlet:<outlet key>`. A missing key returns
`MissingLedgerKey`; a missing recipe returns `MissingRecipe`.

The event is `fulfilled`, and `OrderFulfilled` is dispatched after the commit.

## Void

`void` cancels an order before fulfillment.

```rust
let voided = cashier.void(order.id, "customer left").await?;
assert_eq!(voided.status, lecibangkok_laravel::OrderStatus::Void);
```

The reason is trimmed and must be 1 to 255 bytes. A void order returns unchanged. A fulfilled,
refunded, or partially refunded order returns `InvalidStatus`
([`src/services/cashier/void.rs:18-38`](../src/services/cashier/void.rs#L18-L38)).

The method:

1. Releases open claims.
2. Revokes the active coupon, if any.
3. For each captured cash payment, writes a `refund` cash movement for the negative amount and
   marks the payment `void`.
4. Sets the order to `void`, `paid_total` to zero, `change_total` to zero, and `voided_at`.
5. Writes one `void` event with the reason.

A non-cash payment is marked `void` without a cash movement or an outside refund call. A paid
order can be voided before fulfillment; its earned loyalty points are not reversed.

## Refund

`refund` gives money back after payment, and returns stock when the order was fulfilled.

```rust
use lecibangkok_laravel::Refund;

let refund = cashier
    .refund(
        order.id,
        Refund::new("cold")
            .lines([line_id])
            .method(PaymentMethodInput::Cash)
            .idempotency_key("refund-1"),
    )
    .await?;

assert_eq!(refund.status, lecibangkok_laravel::RefundStatus::Done);
```

The order must be `paid`, `fulfilled`, or `partially_refunded`. The selected lines must be active
lines of the order. With no line list, every active line is selected. With no amount, the refund
amount is the sum of the selected `line_total`
([`src/services/cashier/refund.rs:51-84`](../src/services/cashier/refund.rs#L51-L84),
[`src/services/cashier/refund.rs:200-231`](../src/services/cashier/refund.rs#L200-L231)).

The refund may not exceed `paid_total - refunded_total`. It is stored as `done` with the reason,
optional payment ID, method, and idempotency key
([`src/services/cashier/refund.rs:106-116`](../src/services/cashier/refund.rs#L106-L116)).

If the order was fulfilled:

| Line mode | Reversal |
| --- | --- |
| `Service` | Nothing |
| `Prepared` | Find the kitchen record by line key and `reverse_fulfillment` |
| `Stocked` | `Ledger::apply` with `+line.quantity`, kind `refund` |

Each selected line becomes `refunded`. If no active line remains, the active coupon is revoked
and the earned points are redeemed back. A cash refund writes one negative `refund` cash
movement ([`src/services/cashier/refund.rs:118-158`](../src/services/cashier/refund.rs#L118-L158)).

The new order status is `refunded` when no active line remains or the refunded total reaches
`paid_total`, and `partially_refunded` otherwise
([`src/services/cashier/refund.rs:160-167`](../src/services/cashier/refund.rs#L160-L167)). The
`refunded` status is therefore possible after refunding every line for less than the full
amount.

An `OrderRefunded` event is dispatched once per new refund row.

### Refund before fulfillment

A refund on a `paid` order that was not fulfilled does not touch stock, because no stock
movement exists. It records the refund, marks the selected lines `refunded`, and returns cash
when the method is cash.

### Refund method and retries

The method is the explicit `method` when set, then the linked payment method when `payment_id`
is set, then cash ([`src/services/cashier/refund.rs:86-105`](../src/services/cashier/refund.rs#L86-L105)).
A card refund recorded without `payment_id` or `method` therefore becomes a cash movement.

An idempotency key returns the existing refund without a second cash movement. The lookup is
global, not per order, runs before the status check, and the column is `varchar(191)`, so keep
keys short.

The payment status is not changed by a refund. `PaymentStatus::Refunded` exists but no path
writes it. The refund row is the record of the reversal.

## Read helpers

All reads are side-effect free except `totals`, which recomputes and writes
([`src/services/cashier/find.rs:9-90`](../src/services/cashier/find.rs#L9-L90)).

| Method | Returns |
| --- | --- |
| `find_order(id)` | One order or `None` |
| `find_order_by_key(key)` | One order by stable key or `None` |
| `orders_for_shift(shift_id)` | Orders of a shift in write order |
| `order_lines(order_id)` | Lines in write order |
| `line_modifiers(line_id)` | Modifier rows of a line |
| `payments(order_id)` | Payments in write order |
| `refunds(order_id)` | Refunds in write order |
| `discounts(order_id)` | Coupons applied to the order |
| `events(order_id)` | State changes in write order |
| `fulfillments(order_id)` | Order plus kitchen records |

`find_order_by_key` does not trim the key. A key with surrounding spaces does not match.

## One complete sale

This sequence sells two stocked drinks, applies a fixed coupon, pays in full, fulfills, then
refunds one line. The owner records are the same as the quick start.

```rust
use lecibangkok_laravel::{
    AddLine, Cashier, NewOrder, OrderStatus, Payment, PaymentMethodInput, Refund,
};
use nanasmadu_laravel::Channel;

let cashier = Cashier::new();

let order = cashier
    .open(NewOrder::new(outlet.id, register.id, shift.id, Channel::DineIn, "IDR"))
    .await?;

let first = cashier.add_line(order.id, AddLine::new(latte_item, 2)).await?;
let second = cashier.add_line(order.id, AddLine::new(cake_item, 1)).await?;

cashier.apply_coupon(order.id, "SAVE5", None).await?;

cashier.confirm(order.id, "confirm-1").await?;

cashier
    .pay(
        order.id,
        Payment::new(PaymentMethodInput::Cash, 60_000, "IDR")
            .idempotency_key("pay-1"),
    )
    .await?;

cashier.fulfill(order.id, "fulfill-1").await?;

cashier
    .refund(
        order.id,
        Refund::new("one drink returned")
            .lines([first.id])
            .idempotency_key("refund-1"),
    )
    .await?;

let order = cashier.find_order(order.id).await?.expect("order");
assert_eq!(order.status, OrderStatus::PartiallyRefunded);
let lines = cashier.order_lines(order.id).await?;
assert!(lines.iter().any(|line| line.id == first.id && line.status == lecibangkok_laravel::LineStatus::Refunded));
assert!(lines.iter().any(|line| line.id == second.id && line.status == lecibangkok_laravel::LineStatus::Active));
```

The second line stays active. The order remains `partially_refunded` because it still has an
active line and the refund did not reach the full paid total.

## Retry and recovery

| Operation | Repeat behavior |
| --- | --- |
| `open` | Always creates a new order |
| `add_line` | Always creates a new line |
| `apply_coupon` | Revokes the previous coupon and applies the new one |
| `confirm` | Returns the confirmed order unchanged |
| `pay` with a key | Returns the existing payment |
| `pay` without a key | Creates another payment; avoid this on retry |
| `fulfill` | Returns the fulfilled order and existing kitchen records |
| `void` | Returns the void order unchanged |
| `refund` with a key | Returns the existing refund |
| `refund` without a key | Creates another refund, bounded by the refundable amount |

Retry only the calls with a stable idempotency key. For `open`, `add_line`, and `apply_coupon`,
re-read the order before retrying so a duplicate row is not written.
