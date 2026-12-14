# Internals

Write paths, locks, schema, and event boundary for `lecibangkok-laravel` `0.1.2` (commit
`63f4d0c`). Read this before changing a consumer that shares the order tables or listens to the
events.

## 1. Module map

| Path | Responsibility |
| --- | --- |
| `src/lib.rs` | Crate docs, module list, public re-exports |
| `src/provider.rs` | Adds `database/migrations` and runs `discover` |
| `src/error.rs` | `LeciError`, `LeciResult`, owner wrappers, `unpack` |
| `src/events.rs` | `OrderPaid`, `OrderFulfilled`, `OrderRefunded` |
| `src/models/*` | One model per table; the column enum lives with its model |
| `src/services/cashier/mod.rs` | `Cashier`, shared lookups, `recalculate`, `requirements` |
| `src/services/cashier/open.rs` | `open` |
| `src/services/cashier/add_line.rs` | `add_line` |
| `src/services/cashier/apply_coupon.rs` | `apply_coupon` |
| `src/services/cashier/confirm.rs` | `confirm`, optional stock claims |
| `src/services/cashier/pay.rs` | `pay`, captured total, loyalty award |
| `src/services/cashier/fulfill.rs` | `fulfill`, kitchen records, sale movements |
| `src/services/cashier/void.rs` | `void`, claim release, cash reversal |
| `src/services/cashier/refund.rs` | `refund`, line selection, reversal |
| `src/services/cashier/find.rs` | `totals` and the read methods |
| `src/support/*` | Normalizers, money helpers, location, types |

The module tree is private. Consumers import from the crate root
([`src/lib.rs:26-37`](../../../../src/lib.rs#L26-L37)).

## 2. Schema

One migration creates seven tables
([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:3-154`](../../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L3-L154)).

| Table | Key columns | Constraints |
| --- | --- | --- |
| `lecibangkok_orders` | `key`, `outlet_id`, `register_id`, `shift_id`, `customer_contact_id`, `member_id`, `status`, `channel`, `currency`, eight totals, `points_earned`, `points_redeemed`, `notes`, five timestamps | `key` unique; indexes on `outlet_id`, `shift_id`, `status` |
| `lecibangkok_order_lines` | `order_id`, `product_item_id`, `variant_id`, `recipe_id`, `quantity`, `unit_price`, five line amounts, `status`, `notes` | FK `order_id` cascade; index on `order_id` |
| `lecibangkok_line_modifiers` | `line_id`, `modifier_id`, `quantity` (default 1), `price_delta` | FK `line_id` cascade; index on `line_id` |
| `lecibangkok_payments` | `order_id`, `method`, `amount`, `currency`, `reference`, `status`, `paid_at`, `idempotency_key` | FK `order_id` cascade; `idempotency_key` unique, `varchar(191)`; index on `order_id` |
| `lecibangkok_refunds` | `order_id`, `payment_id`, `amount`, `reason`, `status`, `refunded_at`, `idempotency_key` | FK `order_id` cascade; `idempotency_key` unique, `varchar(191)`; index on `order_id` |
| `lecibangkok_order_discounts` | `order_id`, `coupon_id`, `code`, `amount`, `currency`, `redemption_id`, `revoked_at` | FK `order_id` cascade; index on `order_id` |
| `lecibangkok_order_events` | `order_id`, `kind`, `payload` (JSON), `created_at` | FK `order_id` cascade; index on `order_id` |

The package owns these tables. It does not query the tables of `nanasmadu`, `nanasmuda`,
`pisangambon`, `jambubiji`, `manggagedong`, `markisaungu`, or `jeruknipis`; it calls their
lookup services and records only IDs, money, and status in its own rows.

## 3. Transaction and lock matrix

| Method | Transaction | Order lock | Writes | Owner calls |
| --- | --- | --- | --- | --- |
| `open` | Yes, after validation | No | One order, one `opened` event | `find_outlet`, `find_register`, `find_shift` |
| `add_line` | Yes | `lock_for_update` | One line, modifier rows, recalculated amounts | Catalogue and recipe lookups |
| `apply_coupon` | Yes | `lock_for_update` | One discount row, recalculated amounts | `CouponEngine::redeem` |
| `confirm` | Yes | `lock_for_update` | Status and `confirmed_at`, one event, optional claims | `Ledger::claim`, recipe explosion |
| `pay` | Yes | `lock_for_update` | One payment, order totals, one event | `record_cash`, `Loyalty::earn` |
| `fulfill` | Yes | `lock_for_update` | Status and `fulfilled_at`, one event, kitchen rows, ledger rows | `Kitchen::fulfill`, `Ledger::apply`, `release_claims` |
| `void` | Yes | `lock_for_update` | Payment status, order status and totals, one event | `release_claims`, `CouponEngine::revoke`, `record_cash` |
| `refund` | Yes | `lock_for_update` | One refund, line statuses, order status, one event | `reverse_line`, `reverse_points`, `CouponEngine::revoke`, `record_cash` |
| `totals` | No | No | Line allocations and the order row | Catalogue and outlet reads |
| Other reads | No | No | Nothing | `Kitchen::fulfillments_for_order` for `fulfillments` |

`lock_order` is `lock_for_update` on the order row
([`src/services/cashier/mod.rs:85-92`](../../../../src/services/cashier/mod.rs#L85-L92)). `open`
validates the outlet, register, and shift before the transaction and outside the lock
([`src/services/cashier/open.rs:39-43`](../../../../src/services/cashier/open.rs#L39-L43)).

## 4. Status writes

| Transition | Written by | Anchor |
| --- | --- | --- |
| none to `draft` | `open` | [`src/services/cashier/open.rs:43-76`](../../../../src/services/cashier/open.rs#L43-L76) |
| `draft` to `confirmed` | `confirm` | [`src/services/cashier/confirm.rs:77-89`](../../../../src/services/cashier/confirm.rs#L77-L89) |
| `confirmed` to `paid` | `pay` when the captured total reaches `grand_total` | [`src/services/cashier/pay.rs:110-142`](../../../../src/services/cashier/pay.rs#L110-L142) |
| `paid` to `fulfilled` | `fulfill` | [`src/services/cashier/fulfill.rs:84-96`](../../../../src/services/cashier/fulfill.rs#L84-L96) |
| any pre-fulfillment to `void` | `void` | [`src/services/cashier/void.rs:75-89`](../../../../src/services/cashier/void.rs#L75-L89) |
| `paid`, `fulfilled`, `partially_refunded` to `partially_refunded` or `refunded` | `refund` | [`src/services/cashier/refund.rs:160-167`](../../../../src/services/cashier/refund.rs#L160-L167) |

No method writes `LineStatus::Void` or `PaymentStatus::Refunded`. A voided line does not exist:
`void` cancels the order, not individual lines.

`refund` ends as `refunded` when no active line remains or the refunded total reaches
`paid_total`, whichever comes first
([`src/services/cashier/refund.rs:131-167`](../../../../src/services/cashier/refund.rs#L131-L167)).
A refunded line becomes `LineStatus::Refunded` and drops out of later totals.

## 5. Recalculation

`recalculate` is the single source of totals
([`src/services/cashier/mod.rs:227-322`](../../../../src/services/cashier/mod.rs#L227-L322)):

1. Read the order and its outlet. The outlet supplies `service_charge_bps` and `tax_rate_bps`.
2. Keep active lines and sum `line_subtotal`, failing on overflow.
3. Take the active discount amount, or zero.
4. Allocate the discount across active lines by `line_subtotal.max(0)` with the largest
   remainder ([`src/services/cashier/mod.rs:243-249`](../../../../src/services/cashier/mod.rs#L243-L249)).
5. For each line, compute `net`, service on the net when the product is service chargeable, tax
   on `net + service` when the product is taxable, and `line_total`.
6. Write `line_discount`, `line_service`, `line_tax`, and `line_total` per line.
7. Write the order totals. `rounding_total` is always zero. `change_total` is
   `paid_total.saturating_sub(grand_total).max(0)`.

Because allocation uses `line_subtotal.max(0)`, a line with a negative subtotal gets a zero
weight and a zero discount share but still contributes its negative subtotal to the order
subtotal.

## 6. Claims and fulfillment

`ReservationMode::Claim` changes `confirm`, not `fulfill`:

- `confirm` computes `requirements` from the active lines. A stocked line needs `quantity`; a
  prepared line explodes its pinned recipe with `Recipes::explode(recipe_id, quantity, &[], true)`.
  A service line needs nothing
  ([`src/services/cashier/mod.rs:325-364`](../../../../src/services/cashier/mod.rs#L325-L364)).
- Each requirement becomes one `Ledger::claim` with owner `order:<order key>`, window
  `hold_seconds`, and key `lecibangkok:claim:<order key>:<confirm key>`
  ([`src/services/cashier/confirm.rs:49-75`](../../../../src/services/cashier/confirm.rs#L49-L75)).
- `fulfill` releases held claims first, then moves stock. A stocked line writes
  `ApplyStock::new(key, "outlet:<outlet key>", -quantity, "sale")` with key
  `lecibangkok:sale:<order key>:<line id>:<fulfill key>`
  ([`src/services/cashier/fulfill.rs:46-80`](../../../../src/services/cashier/fulfill.rs#L46-L80)).
- A prepared line writes one `Kitchen::fulfill` with key `lecibangkok:<order key>:<line id>`
  ([`src/services/cashier/mod.rs:207-210`](../../../../src/services/cashier/mod.rs#L207-L210)).
- `release_claims` asks for at most 100 held claims, so a very large order can leave claims
  behind ([`src/services/cashier/mod.rs:212-224`](../../../../src/services/cashier/mod.rs#L212-L224)).

In `ReservationMode::None`, stock leaves only at `fulfill`; a paid order that is never fulfilled
moves no stock. Fulfillment order is: service lines do nothing, prepared lines go to the kitchen,
stocked lines move the ledger.

## 7. Refund reversal

The reversal depends on whether the order was fulfilled, not on its current status:

- `paid` but not fulfilled: no stock returns and no kitchen record is reversed. Only lines,
  refund row, coupon, points, cash, and status change
  ([`src/services/cashier/refund.rs:118-129`](../../../../src/services/cashier/refund.rs#L118-L129)).
- fulfilled: a stocked line writes `+quantity` with kind `refund` and key
  `lecibangkok:refund:<refund id>:<line id>`; a prepared line finds its kitchen record by key and
  reverses it ([`src/services/cashier/refund.rs:250-287`](../../../../src/services/cashier/refund.rs#L250-L287)).

Loyalty and coupon reversal run only when `remaining_active == 0`. `reverse_points` calls
`Loyalty::redeem(member, points_earned, ...)` with key `lecibangkok:points-refund:<order key>`
([`src/services/cashier/refund.rs:137-148`](../../../../src/services/cashier/refund.rs#L137-L148),
[`src/services/cashier/refund.rs:289-308`](../../../../src/services/cashier/refund.rs#L289-L308)).
A partial refund therefore keeps both the coupon and the points.

A cash refund writes one negative `refund` cash movement for the refund amount. A non-cash
refund writes no movement and calls no outside provider.

## 8. Event boundary

Three events exist ([`src/events.rs:5-32`](../../../../src/events.rs#L5-L32)):

| Event | Fired when | Dispatch site |
| --- | --- | --- |
| `OrderPaid` | The captured total reaches `grand_total` | [`src/services/cashier/pay.rs:151-153`](../../../../src/services/cashier/pay.rs#L151-L153) |
| `OrderFulfilled` | A paid order becomes `fulfilled` | [`src/services/cashier/fulfill.rs:105-111`](../../../../src/services/cashier/fulfill.rs#L105-L111) |
| `OrderRefunded` | A new refund row is written | [`src/services/cashier/refund.rs:184-194`](../../../../src/services/cashier/refund.rs#L184-L194) |

Each event dispatches after `unpack` returns and the transaction commits. A listener error is
returned to the caller after the write is durable. `void` has no public event; it writes an
`OrderEventKind::Void` row inside the transaction only.

The `OrderEvent` rows are the audit trail: `opened`, `confirmed`, `paid`, `fulfilled`, `void`,
`refunded`. They are written inside the same transaction as the state change.

## 9. Keys and idempotency

- Order key: `format!("{millis:013x}{counter:04x}")` from a process-wide `AtomicU64`. It is
  unique per process, not across processes
  ([`src/services/cashier/open.rs:12-20`](../../../../src/services/cashier/open.rs#L12-L20)).
- `confirm` key: normalized by `normalize_key`, used in the claim key and the event payload. A
  second `confirm` on a confirmed order returns early and does not use the key.
- `fulfill` key: same normalizer, used in the sale movement key.
- `pay` key: optional, normalized by `normalize_optional`, looked up globally before the currency
  and status checks.
- `refund` key: optional, same lookup order.
- Kitchen key: `lecibangkok:<order key>:<line id>`, stable across retries.
- Claim key: `lecibangkok:claim:<order key>:<confirm key>`.
- Sale key: `lecibangkok:sale:<order key>:<line id>:<fulfill key>`.
- Refund stock key: `lecibangkok:refund:<refund id>:<line id>`.
- Points keys: `lecibangkok:points:<order key>` and
  `lecibangkok:points-refund:<order key>`.

## 10. Configuration

`CashierConfig` defaults to `ReservationMode::None`, `hold_seconds: 900`, and
`points_per_100_minor: 0`
([`src/support/types/cashier_config.rs:5-21`](../../../../src/support/types/cashier_config.rs#L5-L21)).
`hold_seconds` is raised to at least one before use. `points_per_100_minor` of zero disables
earning; a positive value awards `grand_total / 100 * rate` points to the member when the order
is paid ([`src/services/cashier/pay.rs:186-213`](../../../../src/services/cashier/pay.rs#L186-L213)).

## 11. Known gaps

The full drift list is in [compatibility.md](compatibility.md) and
[docs/compatibility.md](../../../../docs/compatibility.md). The ones that change behavior:

- `totals` writes without a transaction or order lock.
- Idempotency keys are global and the normalizer allows more bytes than the column.
- `void` does not reverse loyalty points.
- `refund` reverses points only on a full refund by remaining active lines.
- Cash overpayment writes one movement for the tendered amount; change is not a movement.
- `rounding_total` stays zero and `points_redeemed` is never written.
- Prepared requirements ignore modifiers.
- `open` does not check outlet or register active flags, nor the outlet currency.
- Catalogue query failures lose the catalogue error type.
