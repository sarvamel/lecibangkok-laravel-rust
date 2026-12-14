# Introduction

`lecibangkok-laravel` gives a Laravel for Rust application one sale at a time: an order, its
lines, payments, discounts, refunds, and the state changes between them. It is the cashier
package. It owns the order transaction and calls the owner packages for everything it does not
store itself.

Package `lecibangkok-laravel` `0.1.2` (commit `63f4d0c`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## Who this is for

The package serves an application that sells products through an outlet and needs to answer
five questions:

- What is on this order, at which price, and for which outlet and shift?
- What does the customer owe after a coupon, service charge, and tax?
- What was paid, in which method, and how much change is due?
- What stock left the store when the order was fulfilled?
- What was refunded, and what happened to the stock and the drawer?

The reader is expected to know the `laravel-rust` application builder, service providers,
migrations, and the owner packages used for catalogue, stock, kitchen, and outlets. The package
does not teach the framework or the owner packages.

## Three documents

- **README** is the front page: scope, install, quick start, rules, and links.
- **docs/usage.md** is the task guide: one section per operation, plus one complete sale.
- **the skill** in `.opencode/skills/lecibangkok-laravel/` is the agent reference: exact
  signatures, footguns, internals, and the evidence ledger.

This page explains the model. It is the shortest path to deciding whether the package fits.

## What the package does not do

- It does not create or edit products, prices, variants, or modifiers. Those live in
  `nanasmadu-laravel`.
- It does not create outlets, registers, shifts, or staff. Those live in `jeruknipis-laravel`
  and `salakbali-laravel`.
- It does not own a stock balance. It writes signed movements through `jambubiji-laravel`.
- It does not own a recipe or a kitchen fulfillment. It calls `pisangambon-laravel` and
  `manggagedong-laravel`.
- It does not create or validate a coupon. It redeems through `nanasmuda-laravel`.
- It does not enroll a member or define a points rate. It awards and reverses points through
  `markisaungu-laravel`.
- It does not convert a stocked line to another unit. A stocked line consumes its quantity in
  the item base unit.
- It does not refund a card or QRIS payment through a payment provider. It records the refund
  and, for cash, one negative cash movement.
- It does not expose HTTP, auth, or UI.

## The service

`Cashier` is a zero-size service with a small configuration value. Construct it with
`Cashier::new()`, `Cashier::with_reservation(mode)`, or `Cashier::with_config(config)`, then
reuse the value ([`src/services/cashier/mod.rs:25-64`](../src/services/cashier/mod.rs#L25-L64)).

The methods split into five groups:

| Group | Methods | Effect |
| --- | --- | --- |
| Build | `open`, `add_line`, `apply_coupon` | Build a draft order |
| Money in | `confirm`, `pay` | Confirm, claim stock, capture a payment |
| Hand over | `fulfill` | Move stock or consume ingredients |
| Reverse | `void`, `refund` | Release, revoke, return money and stock |
| Read | `totals`, `find_order`, `order_lines`, `payments`, `refunds`, `discounts`, `events`, `fulfillments`, `orders_for_shift` | Inspect without writing state |

All write methods run inside one `laravel-rust` transaction. The package owns the outer
transaction; each call into an owner package runs inside it.

## Lifecycle

```text
open -> draft
draft -> add_line -> draft
draft -> apply_coupon -> draft
draft -> confirm -> confirmed
confirmed -> pay (partial) -> confirmed
confirmed -> pay (full) -> paid
paid -> fulfill -> fulfilled
draft | confirmed | paid -> void -> void
paid | fulfilled | partially_refunded -> refund -> partially_refunded | refunded
```

The stored names are `draft`, `confirmed`, `paid`, `fulfilled`, `partially_refunded`,
`refunded`, and `void` ([`src/models/order.rs:7-40`](../src/models/order.rs#L7-L40)). Every
transition writes one `OrderEvent` with a kind and an optional payload
([`src/models/order_event.rs:38-51`](../src/models/order_event.rs#L38-L51)).

## Ownership map

| Need | Owner package | What Lecibangkok stores |
| --- | --- | --- |
| Product, variant, modifier, price | `nanasmadu-laravel` | Item IDs, variant ID, modifier rows, unit price |
| Recipe | `pisangambon-laravel` | Pinned `recipe_id` on the line |
| Stock | `jambubiji-laravel` | No balance; only the movements it writes |
| Kitchen | `manggagedong-laravel` | No fulfillment row; only the key it supplies |
| Outlet, register, shift, cash | `jeruknipis-laravel` | IDs and cash movement calls |
| Contact | `salakbali-laravel` | Optional customer contact ID |
| Coupon | `nanasmuda-laravel` | Discount row and redemption ID |
| Loyalty | `markisaungu-laravel` | Points earned on the order row |
| Money and currency | `dukupalembang-laravel` | Integer minor units and currency code |

The package never stores a product name, a price table, a stock balance, or a cash balance. It
stores IDs, amounts, and the decisions it made.

## Money

Every amount is an integer in minor units. A currency with exponent zero stores whole units, and
a currency with exponent two stores cents. `dukupalembang` validates the code and performs the
basis point math and allocation ([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12),
[`src/support/mul_bps.rs:6-10`](../src/support/mul_bps.rs#L6-L10)).

The package stores the code on the order, payment, and discount, and compares those codes before
mixing amounts. A mismatch returns `CurrencyMismatch`.

## Reading path

1. Read the lifecycle above and the README rules.
2. Read [usage.md](usage.md) for the operation that matches the task.
3. Read [errors.md](errors.md) before writing retries.
4. Read [architecture.md](architecture.md) before changing a write path.
5. Use the skill for exact signatures and the drift ledger.
