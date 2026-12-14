# Errors and pitfalls

Error contract for `lecibangkok-laravel` `0.1.2` (commit `63f4d0c`). The prose version with
recovery steps per operation is [docs/errors.md](../../../../docs/errors.md).

## 1. How an error reaches the caller

Every method returns `LeciResult<T>`. A method normalizes its input, runs one
`laravel::db::transaction`, then passes the outcome through `unpack`
([`src/error.rs:181-214`](../../../../src/error.rs#L181-L214)). `unpack` tries, in order:

1. `LeciError`, cloned back.
2. `CouponError` to `Coupon`.
3. `DukuError` to `Money { reason }`, with the type flattened to a string.
4. `SawoError` to `Unit`.
5. `LedgerError` to `Ledger`.
6. `ManggaError` to `Kitchen`.
7. `PisangError` to `Recipe`.
8. `MarkisaError` to `Loyalty`.
9. `JerukError` to `Outlet`.
10. Anything else to `Database`.

A failed transaction rolls back every row the method wrote. A durable write plus a failed event
listener is the one exception: `pay`, `fulfill`, and `refund` commit first, then dispatch.

## 2. Variants

### Input

| Variant | Message | Raised by | Recovery |
| --- | --- | --- | --- |
| `InvalidValue { value }` | invalid value | Key empty, over 150 bytes, or with whitespace; text empty or over 255 bytes; empty coupon code; hold duration overflow | Trim and shorten the value; keys take no spaces |
| `InvalidQuantity(i64)` | invalid quantity | Line quantity at or below zero; non-positive recipe explosion | Pass at least one and fix the recipe |
| `InvalidAmount(i64)` | invalid amount | Payment or refund at or below zero; checked arithmetic overflow | Pass a positive amount and keep totals inside `i64` |
| `InvalidCurrency { currency, reason }` | invalid currency | `dukupalembang` rejects the code | Use three ASCII uppercase letters |
| `CurrencyMismatch { expected, found }` | currency mismatch | Payment, price, or modifier currency differs from the order | Use one currency for every row |

### Lookup

| Variant | Message | Raised by | Recovery |
| --- | --- | --- | --- |
| `OrderNotFound(i64)` | order does not exist | A write method locks a missing order | Re-read the ID; `find_order` returns `None` instead |
| `LineNotFound(i64)` | order line does not exist | A refund names a missing or non-active line; an internal line load misses | Select active line IDs |
| `PaymentNotFound(i64)` | payment does not exist | A refund names a missing payment or one on another order | Use a payment ID from `payments(order_id)` |
| `ProductNotFound(i64)` | product does not exist | No product wraps the catalogue item | Create the product through `nanasmadu` |
| `ProductInactive(i64)` | product is not active | The product is inactive | Activate the product |
| `VariantNotFound(i64)` | variant does not exist | Missing, inactive, or foreign variant | Use an active variant of the same product |
| `ModifierNotFound(i64)` | modifier does not exist | Missing or inactive modifier | Use an active modifier |
| `OutletNotFound(i64)` | outlet does not exist | The outlet ID is missing | Create the outlet through `jeruknipis` |
| `RegisterNotFound(i64)` | register does not exist | The register ID is missing | Create the register on the outlet |
| `ShiftNotFound(i64)` | shift does not exist | The shift ID is missing | Open a shift on the register |

### State

| Variant | Message | Raised by | Recovery |
| --- | --- | --- | --- |
| `InvalidStatus { id, status, action }` | order is `status` and cannot `action` | The order is not in an allowed state | Re-read the order and follow the lifecycle |
| `EmptyOrder(i64)` | order has no lines | Confirm or refund with no active line; coupon with no positive subtotal | Add an active line |
| `RegisterOutletMismatch { register, outlet }` | register does not belong to outlet | The register is from another outlet | Use the register of the order outlet |
| `ShiftRegisterMismatch { shift, register }` | shift does not run on register | The shift belongs to another register or outlet | Use the shift of the order register |
| `ShiftClosed(i64)` | shift is closed | The shift is not open | Open a new shift |
| `Overpayment { amount, remaining }` | payment exceeds the remaining | A non-cash amount is above the remainder | Reduce the amount or use cash |
| `OverRefund { amount, remaining }` | refund exceeds the remaining | The amount is above `paid_total - refunded_total` | Refund at most the remainder |

### Owner data

| Variant | Message | Raised by | Recovery |
| --- | --- | --- | --- |
| `MissingRecipe(i64)` | order line has no recipe | A prepared line has no pinned recipe version | Activate the recipe, then add the line again |
| `MissingLedgerKey(i64)` | item has no ledger key | A stocked item lacks `ledger_key` | Set the item `ledger_key` |
| `InsufficientStock { item, available, required }` | not enough stock | Never constructed | Handle `Ledger`; a short balance comes from `jambubiji` |
| `DuplicateKey { key }` | key already exists | Never constructed | Handle `Database`; the unique index rejects it |

### Wrapped and framework

| Variant | Message | Raised by | Recovery |
| --- | --- | --- | --- |
| `Coupon(CouponError)` | the coupon failed | Redeem or revoke fails | Match `CouponError` |
| `Money { reason }` | the money failed | Basis point math, allocation, or conversion fails | Fit the amount and rate to the currency |
| `Unit(SawoError)` | the unit failed | Incompatible unit in a recipe explosion | Fix the recipe units |
| `Ledger(LedgerError)` | the ledger failed | Claim, movement, or release fails | Match `LedgerError`; seed stock or shorten the key |
| `Kitchen(ManggaError)` | the kitchen failed | Fulfillment write, lookup, or reversal fails | Match `ManggaError` |
| `Recipe(PisangError)` | the recipe failed | Recipe selection or explosion fails | Activate a recipe and fix its lines |
| `Loyalty(MarkisaError)` | the loyalty failed | Earn or redeem fails | Match `MarkisaError`; a missing member is usual |
| `Outlet(JerukError)` | the outlet failed | Outlet, register, shift, or cash call fails | Match `JerukError` |
| `Database(laravel::Error)` | the cashier store failed | Framework failure, or any untyped error | Read the inner error |

## 3. Retry matrix

| Call | Retry with the same input | Result |
| --- | --- | --- |
| `open` | No | A second order is created |
| `add_line` | No | A second line is created |
| `apply_coupon` | No | The first coupon is revoked and the code is redeemed again |
| `confirm` | Yes | A confirmed order is returned unchanged |
| `pay` with a key | Yes | The stored payment is returned |
| `pay` without a key | No | A second payment is created |
| `fulfill` | Yes | The fulfilled order and kitchen records are returned |
| `void` | Yes | A void order is returned unchanged |
| `refund` with a key | Yes | The stored refund is returned |
| `refund` without a key | No | A second refund is created within the refundable bound |

## 4. Pitfalls

- **The idempotency lookup runs first.** A repeated payment key returns the stored row before
  the currency and status checks, even when its order is now void or refunded
  ([`src/services/cashier/pay.rs:38-62`](../../../../src/services/cashier/pay.rs#L38-L62)).
  The refund lookup behaves the same
  ([`src/services/cashier/refund.rs:42-61`](../../../../src/services/cashier/refund.rs#L42-L61)).
- **Keys are global, not per order.** A key reused on another order returns the earlier row
  ([`src/services/cashier/pay.rs:38-45`](../../../../src/services/cashier/pay.rs#L38-L45),
  [`src/services/cashier/refund.rs:42-47`](../../../../src/services/cashier/refund.rs#L42-L47)).
- **The key normalizer allows 255 bytes; the column holds 191.** A long key passes validation
  and fails as `Database`
  ([`src/support/normalize_optional.rs:3-20`](../../../../src/support/normalize_optional.rs#L3-L20),
  [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).
- **`Database` hides the cause.** A missing migration, a unique collision, and an overlong value
  all arrive as `Database`; read the inner `laravel::Error`
  ([`src/error.rs:162-171`](../../../../src/error.rs#L162-L171)).
- **Catalogue lookups flatten the catalogue error.** `product` and `item` map a query failure to
  `Database`, so no `nanasmadu` error can be matched from those paths
  ([`src/services/cashier/mod.rs:118-132`](../../../../src/services/cashier/mod.rs#L118-L132)).
- **A duplicate key is `Database`.** `DuplicateKey` has no constructor
  ([`src/error.rs:35-40`](../../../../src/error.rs#L35-L40)).
- **A short balance is `Ledger`.** `InsufficientStock` has no constructor
  ([`src/error.rs:125-134`](../../../../src/error.rs#L125-L134)).
- **`Money` keeps only a string.** A `DukuError` loses its type in
  [`src/error.rs:173-179`](../../../../src/error.rs#L173-L179).
- **A listener error follows a committed write.** Retrying `pay` or `refund` with the same key
  returns the stored row instead of repeating the write
  ([`src/services/cashier/pay.rs:149-155`](../../../../src/services/cashier/pay.rs#L149-L155),
  [`src/services/cashier/refund.rs:184-194`](../../../../src/services/cashier/refund.rs#L184-L194)).
- **`LineNotFound` also means "already refunded".** The selector only sees active lines
  ([`src/services/cashier/refund.rs:200-231`](../../../../src/services/cashier/refund.rs#L200-L231)).
- **A claim failure rolls back the confirmation.** The order stays `draft`
  ([`src/services/cashier/confirm.rs:49-93`](../../../../src/services/cashier/confirm.rs#L49-L93)).
- **`totals` can fail after it wrote rows.** It is not transactional; an overflow midway leaves
  earlier line updates in place
  ([`src/services/cashier/find.rs:11-13`](../../../../src/services/cashier/find.rs#L11-L13)).
- **`shift` is validated outside the `open` transaction.** A shift can close between the check
  and the insert ([`src/services/cashier/open.rs:39-43`](../../../../src/services/cashier/open.rs#L39-L43)).

## 5. Triage order

1. Read the variant and its message. `InvalidStatus` carries the actual status and action.
2. For `Database`, read the inner error text before changing anything.
3. For `Ledger` or `Kitchen`, the failure is in the owner package; check its error type.
4. For a repeated key, call the same method again with the same key and compare IDs before
   assuming a double write.
5. Only then change the input or the owner data.
