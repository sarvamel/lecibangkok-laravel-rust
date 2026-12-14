# Errors

Every public method returns `LeciResult<T>`, which is `Result<T, LeciError>`
([`src/error.rs:1-6`](../src/error.rs#L1-L6)). This page lists all 35 variants, the paths that
raise each one, and the recovery expected from a caller. It targets `lecibangkok-laravel`
`0.1.2` at commit `63f4d0c`.

## How an error reaches the caller

A cashier method validates its input, then runs one `laravel::db::transaction`. Owner package
calls run inside that transaction. When the transaction returns a `laravel::Error`, `unpack`
downcasts it to a typed error and wraps the result in `LeciError`
([`src/error.rs:181-214`](../src/error.rs#L181-L214)). The order is:

1. A `LeciError` that was already stored is cloned back.
2. A `CouponError`, `DukuError`, `SawoError`, `LedgerError`, `ManggaError`, `PisangError`,
   `MarkisaError`, or `JerukError` is wrapped in its matching variant.
3. Any other error becomes `Database`.

A transaction that fails rolls back every row the method wrote, so a failed `confirm`, `pay`,
`fulfill`, `void`, or `refund` leaves no partial order state. The event for `pay`, `fulfill`,
and `refund` is dispatched after the commit, so a listener error is returned after a durable
write ([`src/services/cashier/pay.rs:149-155`](../src/services/cashier/pay.rs#L149-L155),
[`src/services/cashier/fulfill.rs:103-111`](../src/services/cashier/fulfill.rs#L103-L111),
[`src/services/cashier/refund.rs:184-194`](../src/services/cashier/refund.rs#L184-L194)).

## Variant table

### Input validation

| Variant | Raised when | Paths | Recovery |
| --- | --- | --- | --- |
| `InvalidValue { value }` | A key is empty, over 150 bytes, or contains whitespace; a reason or note is empty or over 255 bytes; a code is empty; a hold duration overflows | `src/support/normalize_key.rs:8-12`, `src/support/normalize_text.rs:8-12`, `src/support/normalize_optional.rs:15-17`, `src/services/cashier/apply_coupon.rs:24-26`, `src/services/cashier/confirm.rs:52-56` | Trim the value, shorten it, and remove whitespace from keys |
| `InvalidQuantity(i64)` | A line quantity is zero or negative; a recipe explosion returns a non-positive quantity | `src/support/positive.rs:3-9`, `src/services/cashier/mod.rs:343-346` | Pass a quantity of at least one and fix the recipe |
| `InvalidAmount(i64)` | A payment or refund amount is zero or negative; a checked arithmetic step overflows | `src/support/amount.rs:3-9`, `src/services/cashier/pay.rs:27`, `src/services/cashier/refund.rs:69`, `src/services/cashier/mod.rs:237-241` | Pass a positive amount and keep totals inside `i64` |
| `InvalidCurrency { currency, reason }` | `dukupalembang` rejects the code, so it is not three ASCII uppercase letters | `src/support/normalize_currency.rs:5-12` (`open`, `pay`) | Use a three-letter code such as `IDR` or `USD` |
| `CurrencyMismatch { expected, found }` | A payment, resolved price, or modifier uses a different code from the order | `src/services/cashier/pay.rs:47-53`, `src/services/cashier/add_line.rs:59-65`, `src/services/cashier/add_line.rs:80-86` | Use one currency for the order, payment, price, and modifiers |

### Lookup

| Variant | Raised when | Paths | Recovery |
| --- | --- | --- | --- |
| `OrderNotFound(i64)` | The order ID does not exist when a write method locks it | `src/services/cashier/mod.rs:77-92` | Re-read the order; `find_order` returns `None` instead of this error |
| `LineNotFound(i64)` | A refund names a line that is not active on that order, or an internal line load misses | `src/services/cashier/refund.rs:221-227`, `src/services/cashier/mod.rs:102-108` | Select active line IDs from `order_lines` |
| `PaymentNotFound(i64)` | A refund names a payment that does not exist or belongs to another order | `src/services/cashier/refund.rs:86-101` | Use a payment ID from `payments(order_id)` |
| `ProductNotFound(i64)` | No product row wraps the item ID | `src/services/cashier/mod.rs:118-132` | Create the product for the item through `nanasmadu` |
| `ProductInactive(i64)` | The product is inactive | `src/services/cashier/add_line.rs:39-41` | Activate the product |
| `VariantNotFound(i64)` | The variant is missing, inactive, or belongs to another product | `src/services/cashier/add_line.rs:43-51` | Use an active variant of the same product |
| `ModifierNotFound(i64)` | The modifier is missing or inactive | `src/services/cashier/add_line.rs:70-78` | Use an active modifier |
| `OutletNotFound(i64)` | The outlet ID does not exist | `src/services/cashier/mod.rs:134-150` | Create the outlet through `jeruknipis` |
| `RegisterNotFound(i64)` | The register ID does not exist | `src/services/cashier/mod.rs:151-154` | Create the register on the outlet |
| `ShiftNotFound(i64)` | The shift ID does not exist | `src/services/cashier/mod.rs:163-166` | Open a shift on the register |

### State

| Variant | Raised when | Paths | Recovery |
| --- | --- | --- | --- |
| `InvalidStatus { id, status, action }` | The order is not in a state that allows the action | `src/services/cashier/add_line.rs:28-35`, `src/services/cashier/apply_coupon.rs:31-38`, `src/services/cashier/confirm.rs:29-36`, `src/services/cashier/pay.rs:55-77`, `src/services/cashier/fulfill.rs:32-39`, `src/services/cashier/void.rs:28-38`, `src/services/cashier/refund.rs:51-61` | Re-read the order and follow the lifecycle in [introduction.md](introduction.md) |
| `EmptyOrder(i64)` | A confirm or claim has no active line, a coupon meets a non-positive subtotal, or a refund selects no line | `src/services/cashier/confirm.rs:40-45`, `src/services/cashier/apply_coupon.rs:52-54`, `src/services/cashier/refund.rs:207-217` | Add at least one active line before the call |
| `RegisterOutletMismatch { register, outlet }` | The register belongs to another outlet | `src/services/cashier/mod.rs:156-161` | Use the register of the order outlet |
| `ShiftRegisterMismatch { shift, register }` | The shift belongs to another register or outlet | `src/services/cashier/mod.rs:168-173` | Use the shift of the order register |
| `ShiftClosed(i64)` | The shift is not open | `src/services/cashier/mod.rs:175-177` | Open a new shift |
| `Overpayment { amount, remaining }` | A non-cash payment exceeds the remaining amount | `src/services/cashier/pay.rs:79-81` | Reduce the amount or use cash |
| `OverRefund { amount, remaining }` | A refund exceeds `paid_total - refunded_total` | `src/services/cashier/refund.rs:78-84` | Refund at most the remaining amount |

### Owner data

| Variant | Raised when | Paths | Recovery |
| --- | --- | --- | --- |
| `MissingRecipe(i64)` | A prepared line has no pinned recipe version | `src/services/cashier/fulfill.rs:53-54`, `src/services/cashier/mod.rs:339-341` | Activate the recipe before the line is added, then add the line again |
| `MissingLedgerKey(i64)` | An item that must move or return stock has no ledger key | `src/services/cashier/fulfill.rs:68-69`, `src/services/cashier/mod.rs:334-349`, `src/services/cashier/refund.rs:273-276` | Set the item `ledger_key` |
| `InsufficientStock { item, available, required }` | Never constructed by this package | `src/error.rs:125-134` | Handle `Ledger` instead; a short balance arrives from `jambubiji` |
| `DuplicateKey { key }` | Never constructed by this package | `src/error.rs:35-40` | Handle `Database` instead; the unique index rejects a duplicate |

### Owner and framework wrappers

| Variant | Raised when | Paths | Recovery |
| --- | --- | --- | --- |
| `Coupon(CouponError)` | Redeeming or revoking a coupon fails | `src/services/cashier/apply_coupon.rs:56-74`, `src/services/cashier/void.rs:42-45`, `src/services/cashier/refund.rs:137-145` | Match the nested `CouponError` for the reason |
| `Money { reason }` | Basis point math, allocation, or currency conversion fails | `src/support/mul_bps.rs:6-10`, `src/support/allocate.rs:4-8`, `src/error.rs:173-179` | Use amounts and rates that fit the currency and `i64` |
| `Unit(SawoError)` | A recipe explosion needs an incompatible unit conversion | `src/error.rs:144-146`, `src/services/cashier/mod.rs:341-341` | Fix the recipe units |
| `Ledger(LedgerError)` | A claim, movement, or release fails, including short stock and an invalid key | `src/error.rs:147-149`, `src/services/cashier/fulfill.rs:70-79`, `src/services/cashier/confirm.rs:59-74`, `src/services/cashier/mod.rs:213-224` | Match the nested `LedgerError`; seed stock or shorten the key |
| `Kitchen(ManggaError)` | A fulfillment write, lookup, or reversal fails | `src/error.rs:150-152`, `src/services/cashier/fulfill.rs:55-64`, `src/services/cashier/refund.rs:265-272` | Match the nested `ManggaError` |
| `Recipe(PisangError)` | Recipe selection or explosion fails | `src/error.rs:153-155`, `src/services/cashier/add_line.rs:94-98` | Activate a recipe and fix its lines |
| `Loyalty(MarkisaError)` | Earning or redeeming points fails | `src/error.rs:156-158`, `src/services/cashier/pay.rs:203-210`, `src/services/cashier/refund.rs:298-305` | Match the nested `MarkisaError`; a missing member is the usual cause |
| `Outlet(JerukError)` | An outlet, register, shift, or cash movement call fails | `src/error.rs:159-161`, `src/services/cashier/mod.rs:146-177`, `src/services/cashier/pay.rs:96-104` | Match the nested `JerukError` |
| `Database(laravel::Error)` | The framework fails; also the fallback for an untyped error | `src/error.rs:162-171`, `src/error.rs:212-212` | Inspect the inner error; a missing migration or a constraint failure lands here |

## Common failure paths

### `open`

| Check | Error |
| --- | --- |
| Currency invalid | `InvalidCurrency` |
| Notes over 255 bytes | `InvalidValue` |
| Order key collision | `Database` |
| Outlet missing | `OutletNotFound` |
| Register missing | `RegisterNotFound` |
| Register of another outlet | `RegisterOutletMismatch` |
| Shift missing | `ShiftNotFound` |
| Shift of another register | `ShiftRegisterMismatch` |
| Shift closed | `ShiftClosed` |

### `add_line`

| Check | Error |
| --- | --- |
| Quantity zero or negative | `InvalidQuantity` |
| Order not draft | `InvalidStatus` |
| Product missing or inactive | `ProductNotFound`, `ProductInactive` |
| Variant missing, inactive, foreign | `VariantNotFound` |
| Modifier missing or inactive | `ModifierNotFound` |
| Price or modifier currency differs | `CurrencyMismatch` |
| Prepared product without an active recipe | `Recipe` |
| Subtotal overflow | `InvalidAmount` |

### `pay`

| Check | Error |
| --- | --- |
| Amount zero or negative | `InvalidAmount` |
| Currency invalid | `InvalidCurrency` |
| Order currency differs | `CurrencyMismatch` |
| Order not confirmed, or nothing remains | `InvalidStatus` |
| Non-cash amount over the remainder | `Overpayment` |
| Cash movement fails | `Outlet` |
| Loyalty award fails | `Loyalty` |

### `fulfill`

| Check | Error |
| --- | --- |
| Order not paid | `InvalidStatus` |
| Prepared line without a recipe | `MissingRecipe` |
| Stocked item without a ledger key | `MissingLedgerKey` |
| Kitchen write fails | `Kitchen` |
| Ledger movement fails | `Ledger` |

### `void` and `refund`

| Check | Error |
| --- | --- |
| Reason empty or over 255 bytes | `InvalidValue` |
| Order fulfilled, refunded, or partially refunded (`void`) | `InvalidStatus` |
| Order not paid, fulfilled, or partially refunded (`refund`) | `InvalidStatus` |
| Selected line is missing or not active | `LineNotFound` |
| Selected set is empty | `EmptyOrder` |
| Payment ID missing or foreign | `PaymentNotFound` |
| Refund amount over the refundable | `OverRefund` |
| Coupon revoke fails | `Coupon` |
| Stock return fails | `Ledger` or `MissingLedgerKey` |
| Points reversal fails | `Loyalty` |
| Cash refund fails | `Outlet` |

## Retry rules

| Call | Retry with the same input | Result |
| --- | --- | --- |
| `open` | No | A second order is created |
| `add_line` | No | A second line is created |
| `apply_coupon` | No | The first coupon is revoked and the code is redeemed again |
| `confirm` | Yes | A confirmed order is returned unchanged |
| `pay` with a key | Yes | The stored payment is returned |
| `pay` without a key | No | A second payment is created |
| `fulfill` | Yes | The fulfilled order and its kitchen records are returned |
| `void` | Yes | A void order is returned unchanged |
| `refund` with a key | Yes | The stored refund is returned |
| `refund` without a key | No | A second refund is created within the refundable bound |

## Pitfalls

- **`Database` hides the cause.** A missing migration, a unique-key collision, and a value
  longer than its column all arrive as `Database`. Read the inner `laravel::Error` before
  deciding what failed ([`src/error.rs:162-171`](../src/error.rs#L162-L171)).
- **The catalogue wrappers lose the catalogue error type.** `product` and `item` map a query
  failure to `Database`, so a caller cannot downcast to a catalogue error from those paths
  ([`src/services/cashier/mod.rs:118-132`](../src/services/cashier/mod.rs#L118-L132)).
- **Stock shortage is `Ledger`.** `InsufficientStock` exists but no path builds it. A claim or
  movement that is short returns `Ledger(LedgerError::...)`
  ([`src/services/cashier/fulfill.rs:70-79`](../src/services/cashier/fulfill.rs#L70-L79)).
- **A duplicate key is `Database`.** `DuplicateKey` is never built. The unique index on the
  payment, refund, and order key is the only guard
  ([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:8-8`](../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L8-L8)).
- **Idempotent payment and refund calls return before the status check.** A repeated key
  returns the stored row even when its order is now void or refunded
  ([`src/services/cashier/pay.rs:38-62`](../src/services/cashier/pay.rs#L38-L62),
  [`src/services/cashier/refund.rs:42-61`](../src/services/cashier/refund.rs#L42-L61)). Do not
  read that success as proof the order is still payable.
- **A long idempotency key passes validation and fails in the database.** The normalizer accepts
  255 bytes, and the column is `varchar(191)`
  ([`src/support/normalize_optional.rs:3-20`](../src/support/normalize_optional.rs#L3-L20),
  [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).
- **`Money` keeps only a string.** A `DukuError` is flattened into `Money { reason }`, so the
  original type is gone ([`src/error.rs:173-179`](../src/error.rs#L173-L179)).
- **A listener error follows a committed write.** `pay`, `fulfill`, and `refund` commit before
  the event dispatch. A retry with the same key returns the stored row instead of repeating the
  write ([`src/services/cashier/pay.rs:149-155`](../src/services/cashier/pay.rs#L149-L155)).
- **`LineNotFound` also means "already refunded".** A refund only selects active lines, so
  naming a refunded line returns `LineNotFound`
  ([`src/services/cashier/refund.rs:200-231`](../src/services/cashier/refund.rs#L200-L231)).
- **A claim failure rolls back the confirmation.** In claim mode, a short balance returns
  `Ledger` from `confirm`, and the order stays `draft`
  ([`src/services/cashier/confirm.rs:49-75`](../src/services/cashier/confirm.rs#L49-L75)).

## Reading path

1. [introduction.md](introduction.md) for the lifecycle.
2. [usage.md](usage.md) for the operation that failed.
3. [architecture.md](architecture.md) for the transaction that rolled back.
4. `.opencode/skills/lecibangkok-laravel/references/errors-and-pitfalls.md` for the compact
   agent table.
