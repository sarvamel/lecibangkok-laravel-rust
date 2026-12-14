# API

Exact public surface of `lecibangkok-laravel` `0.1.2` (commit `63f4d0c`). The crate root
re-exports everything listed here ([`src/lib.rs:26-37`](../../../../src/lib.rs#L26-L37)).

## 1. Entry points

```rust
use lecibangkok_laravel::LecibangkokServiceProvider;

let app = laravel::Application::configure()
    .with_providers(|providers| {
        providers.add(LecibangkokServiceProvider);
    })
    .create();
```

`LecibangkokServiceProvider` adds `database/migrations` and calls `discover`
([`src/provider.rs:4-14`](../../../../src/provider.rs#L4-L14)). Register the owner providers
used by the call before it; see `docs/installation.md`.

Public types:

```rust
Cashier, CashierConfig, ReservationMode
NewOrder, AddLine, Payment, PaymentMethodInput, Refund
OrderTotals, FulfillmentResult
Order, OrderStatus, OrderLine, LineStatus, LineModifier
OrderPayment, PaymentMethod, PaymentStatus
OrderRefund, RefundStatus
OrderDiscount, OrderEvent, OrderEventKind
OrderPaid, OrderFulfilled, OrderRefunded
LeciError, LeciResult
```

## 2. Service

```rust
impl Cashier {
    pub fn new() -> Self;
    pub fn with_config(config: CashierConfig) -> Self;
    pub fn with_reservation(mode: ReservationMode) -> Self;
    pub fn config(&self) -> CashierConfig;
}
```

`Cashier` is `Clone + Copy + Debug`, and `Default` calls `new`
([`src/services/cashier/mod.rs:25-64`](../../../../src/services/cashier/mod.rs#L25-L64)).

`CashierConfig`:

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `reservation_mode` | `ReservationMode` | `None` | `Claim` holds stock at confirmation |
| `hold_seconds` | `i64` | 900 | Claim length; raised to at least 1 second |
| `points_per_100_minor` | `i64` | 0 | Points earned per 100 minor units; 0 disables |

Source: [`src/support/types/cashier_config.rs:5-21`](../../../../src/support/types/cashier_config.rs#L5-L21).

`ReservationMode` has `None` (default) and `Claim`
([`src/support/types/reservation_mode.rs:1-9`](../../../../src/support/types/reservation_mode.rs#L1-L9)).

## 3. Write methods

```rust
pub async fn open(&self, input: NewOrder) -> LeciResult<Order>;
pub async fn add_line(&self, order_id: i64, input: AddLine) -> LeciResult<OrderLine>;
pub async fn apply_coupon(
    &self,
    order_id: i64,
    code: &str,
    redeemer: Option<nanasmuda_laravel::Redeemer>,
) -> LeciResult<nanasmuda_laravel::AppliedDiscount>;
pub async fn confirm(&self, order_id: i64, idempotency_key: &str) -> LeciResult<Order>;
pub async fn pay(&self, order_id: i64, input: Payment) -> LeciResult<OrderPayment>;
pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> LeciResult<FulfillmentResult>;
pub async fn void(&self, order_id: i64, reason: &str) -> LeciResult<Order>;
pub async fn refund(&self, order_id: i64, input: Refund) -> LeciResult<OrderRefund>;
```

Behavior summary:

| Method | Accepts status | Result | Idempotent on repeat |
| --- | --- | --- | --- |
| `open` | none | `draft` order | No |
| `add_line` | `draft` | stored line with recalculated totals | No |
| `apply_coupon` | `draft` | `AppliedDiscount` and one discount row | No; revokes the previous coupon |
| `confirm` | `draft`, `confirmed` | `confirmed` order, optional claims | Yes on `confirmed` |
| `pay` | `confirmed` | captured payment, order may become `paid` | Yes with `idempotency_key` |
| `fulfill` | `paid`, `fulfilled` | order plus kitchen records | Yes |
| `void` | not fulfilled/refunded | `void` order | Yes on `void` |
| `refund` | `paid`, `fulfilled`, `partially_refunded` | refund row, order may become `refunded` | Yes with `idempotency_key` |

Anchors: `open` [`src/services/cashier/open.rs:24-81`](../../../../src/services/cashier/open.rs#L24-L81),
`add_line` [`src/services/cashier/add_line.rs:14-144`](../../../../src/services/cashier/add_line.rs#L14-L144),
`apply_coupon` [`src/services/cashier/apply_coupon.rs:16-95`](../../../../src/services/cashier/apply_coupon.rs#L16-L95),
`confirm` [`src/services/cashier/confirm.rs:17-96`](../../../../src/services/cashier/confirm.rs#L17-L96),
`pay` [`src/services/cashier/pay.rs:19-156`](../../../../src/services/cashier/pay.rs#L19-L156),
`fulfill` [`src/services/cashier/fulfill.rs:19-114`](../../../../src/services/cashier/fulfill.rs#L19-L114),
`void` [`src/services/cashier/void.rs:18-96`](../../../../src/services/cashier/void.rs#L18-L96),
`refund` [`src/services/cashier/refund.rs:25-197`](../../../../src/services/cashier/refund.rs#L25-L197).

## 4. Read methods

```rust
pub async fn totals(&self, order_id: i64) -> LeciResult<OrderTotals>;
pub async fn find_order(&self, order_id: i64) -> LeciResult<Option<Order>>;
pub async fn find_order_by_key(&self, key: &str) -> LeciResult<Option<Order>>;
pub async fn orders_for_shift(&self, shift_id: i64) -> LeciResult<Vec<Order>>;
pub async fn order_lines(&self, order_id: i64) -> LeciResult<Vec<OrderLine>>;
pub async fn line_modifiers(&self, line_id: i64) -> LeciResult<Vec<LineModifier>>;
pub async fn payments(&self, order_id: i64) -> LeciResult<Vec<OrderPayment>>;
pub async fn refunds(&self, order_id: i64) -> LeciResult<Vec<OrderRefund>>;
pub async fn discounts(&self, order_id: i64) -> LeciResult<Vec<OrderDiscount>>;
pub async fn events(&self, order_id: i64) -> LeciResult<Vec<OrderEvent>>;
pub async fn fulfillments(&self, order_id: i64) -> LeciResult<FulfillmentResult>;
```

Only `totals` writes: it recomputes line allocations and the order row without a transaction
([`src/services/cashier/find.rs:9-90`](../../../../src/services/cashier/find.rs#L9-L90)). The
other reads return rows in ID order. `find_order_by_key` does not trim its argument
([`src/services/cashier/find.rs:20-23`](../../../../src/services/cashier/find.rs#L20-L23)).

## 5. Inputs

### `NewOrder`

```rust
pub struct NewOrder {
    pub outlet_id: i64,
    pub register_id: i64,
    pub shift_id: i64,
    pub customer_contact_id: Option<i64>,
    pub member_id: Option<i64>,
    pub channel: nanasmadu_laravel::Channel,
    pub currency: String,
    pub notes: Option<String>,
}

impl NewOrder {
    pub fn new(
        outlet_id: i64,
        register_id: i64,
        shift_id: i64,
        channel: nanasmadu_laravel::Channel,
        currency: impl Into<String>,
    ) -> Self;
    pub fn customer(self, contact_id: i64) -> Self;
    pub fn member(self, member_id: i64) -> Self;
    pub fn notes(self, notes: impl Into<String>) -> Self;
}
```

Source: [`src/support/types/new_order.rs:5-56`](../../../../src/support/types/new_order.rs#L5-L56).

### `AddLine`

```rust
pub struct AddLine {
    pub product_item_id: i64,
    pub variant_id: Option<i64>,
    pub quantity: i64,
    pub modifier_ids: Vec<i64>,
    pub notes: Option<String>,
}

impl AddLine {
    pub fn new(product_item_id: i64, quantity: i64) -> Self;
    pub fn variant(self, variant_id: i64) -> Self;
    pub fn modifiers(self, modifier_ids: impl Into<Vec<i64>>) -> Self;
    pub fn notes(self, notes: impl Into<String>) -> Self;
}
```

Source: [`src/support/types/add_line.rs:3-45`](../../../../src/support/types/add_line.rs#L3-L45).
The ID is the catalogue item ID, not the product row ID; the line stores `product.item_id`
([`src/services/cashier/add_line.rs:107-122`](../../../../src/services/cashier/add_line.rs#L107-L122)).

### `Payment`

```rust
pub struct Payment {
    pub method: PaymentMethodInput,
    pub amount: i64,
    pub currency: String,
    pub reference: Option<String>,
    pub idempotency_key: Option<String>,
}

impl Payment {
    pub fn new(method: PaymentMethodInput, amount: i64, currency: impl Into<String>) -> Self;
    pub fn reference(self, reference: impl Into<String>) -> Self;
    pub fn idempotency_key(self, key: impl Into<String>) -> Self;
}
```

Source: [`src/support/types/payment.rs:5-41`](../../../../src/support/types/payment.rs#L5-L41).

### `PaymentMethodInput`

`Cash`, `Card`, `Qris`, `Transfer`, `Other`. `is_cash()` is true only for `Cash`
([`src/support/types/payment_method_input.rs:6-34`](../../../../src/support/types/payment_method_input.rs#L6-L34)).

### `Refund`

```rust
pub struct Refund {
    pub lines: Option<Vec<i64>>,
    pub amount: Option<i64>,
    pub method: Option<PaymentMethodInput>,
    pub reason: String,
    pub payment_id: Option<i64>,
    pub idempotency_key: Option<String>,
}

impl Refund {
    pub fn new(reason: impl Into<String>) -> Self;
    pub fn lines(self, lines: impl Into<Vec<i64>>) -> Self;
    pub fn amount(self, amount: i64) -> Self;
    pub fn method(self, method: PaymentMethodInput) -> Self;
    pub fn payment(self, payment_id: i64) -> Self;
    pub fn idempotency_key(self, key: impl Into<String>) -> Self;
}
```

Source: [`src/support/types/refund.rs:5-62`](../../../../src/support/types/refund.rs#L5-L62).
With no `lines`, every active line is refunded. With no `amount`, the sum of the selected line
totals is used. Method precedence is explicit `method`, then the linked payment method, then
cash ([`src/services/cashier/refund.rs:86-105`](../../../../src/services/cashier/refund.rs#L86-L105)).

### Results

```rust
pub struct OrderTotals {
    pub subtotal: i64,
    pub discount_total: i64,
    pub service_total: i64,
    pub tax_total: i64,
    pub rounding_total: i64,
    pub grand_total: i64,
    pub paid_total: i64,
    pub change_total: i64,
}

pub struct FulfillmentResult {
    pub order: Order,
    pub fulfillments: Vec<manggagedong_laravel::Fulfillment>,
}
```

Sources: [`src/support/types/order_totals.rs:3-20`](../../../../src/support/types/order_totals.rs#L3-L20),
[`src/support/types/fulfillment_result.rs:3-8`](../../../../src/support/types/fulfillment_result.rs#L3-L8).

## 6. Models

### `Order` and `OrderStatus`

`Order` maps to `lecibangkok_orders`
([`src/models/order.rs:42-112`](../../../../src/models/order.rs#L42-L112)):

```rust
pub struct Order {
    pub id: i64,
    pub key: String,
    pub outlet_id: i64,
    pub register_id: i64,
    pub shift_id: i64,
    pub customer_contact_id: Option<i64>,
    pub member_id: Option<i64>,
    pub status: OrderStatus,
    pub channel: nanasmadu_laravel::Channel,
    pub currency: String,
    pub subtotal: i64,
    pub discount_total: i64,
    pub service_total: i64,
    pub tax_total: i64,
    pub rounding_total: i64,
    pub grand_total: i64,
    pub paid_total: i64,
    pub change_total: i64,
    pub points_earned: i64,
    pub points_redeemed: i64,
    pub notes: Option<String>,
    pub opened_at: Timestamp,
    pub confirmed_at: Option<Timestamp>,
    pub paid_at: Option<Timestamp>,
    pub fulfilled_at: Option<Timestamp>,
    pub voided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

`OrderStatus` and its stored strings
([`src/models/order.rs:10-39`](../../../../src/models/order.rs#L10-L39)):

| Variant | Stored |
| --- | --- |
| `Draft` | `draft` |
| `Confirmed` | `confirmed` |
| `Paid` | `paid` |
| `Fulfilled` | `fulfilled` |
| `PartiallyRefunded` | `partially_refunded` |
| `Refunded` | `refunded` |
| `Void` | `void` |

### `OrderLine` and `LineStatus`

`OrderLine` maps to `lecibangkok_order_lines`
([`src/models/order_line.rs:29-69`](../../../../src/models/order_line.rs#L29-L69)):

```rust
pub struct OrderLine {
    pub id: i64,
    pub order_id: i64,
    pub product_item_id: i64,
    pub variant_id: Option<i64>,
    pub recipe_id: Option<i64>,
    pub quantity: i64,
    pub unit_price: i64,
    pub line_subtotal: i64,
    pub line_discount: i64,
    pub line_service: i64,
    pub line_tax: i64,
    pub line_total: i64,
    pub status: LineStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

`LineStatus`: `Active` (`active`), `Void` (`void`), `Refunded` (`refunded`)
([`src/models/order_line.rs:9-27`](../../../../src/models/order_line.rs#L9-L27)). No service
method writes `LineStatus::Void`.

### `LineModifier`

```rust
pub struct LineModifier {
    pub id: i64,
    pub line_id: i64,
    pub modifier_id: i64,
    pub quantity: i64,
    pub price_delta: i64,
    pub created_at: Timestamp,
}
```

Source: [`src/models/line_modifier.rs:4-20`](../../../../src/models/line_modifier.rs#L4-L20).
The service always stores `quantity: 1`.

### `OrderPayment` and payment enums

```rust
pub struct OrderPayment {
    pub id: i64,
    pub order_id: i64,
    pub method: PaymentMethod,
    pub amount: i64,
    pub currency: String,
    pub reference: Option<String>,
    pub status: PaymentStatus,
    pub paid_at: Timestamp,
    pub idempotency_key: Option<String>,
    pub created_at: Timestamp,
}
```

Source: [`src/models/order_payment.rs:63-87`](../../../../src/models/order_payment.rs#L63-L87).

- `PaymentMethod`: `Cash` (`cash`), `Card` (`card`), `Qris` (`qris`), `Transfer` (`transfer`),
  `Other` (`other`); `is_cash()` is true only for `Cash`
  ([`src/models/order_payment.rs:9-38`](../../../../src/models/order_payment.rs#L9-L38)).
- `PaymentStatus`: `Captured` (`captured`), `Void` (`void`), `Refunded` (`refunded`). The service
  writes `Captured` and `Void`; it never writes `Refunded`
  ([`src/models/order_payment.rs:41-61`](../../../../src/models/order_payment.rs#L41-L61)).

### `OrderRefund` and `RefundStatus`

```rust
pub struct OrderRefund {
    pub id: i64,
    pub order_id: i64,
    pub payment_id: Option<i64>,
    pub amount: i64,
    pub reason: String,
    pub status: RefundStatus,
    pub refunded_at: Option<Timestamp>,
    pub idempotency_key: Option<String>,
    pub created_at: Timestamp,
}
```

Source: [`src/models/order_refund.rs:29-51`](../../../../src/models/order_refund.rs#L29-L51).
`RefundStatus` is `Pending` (`pending`), `Done` (`done`), `Void` (`void`); the service writes
`Done` only.

### `OrderDiscount`

```rust
pub struct OrderDiscount {
    pub id: i64,
    pub order_id: i64,
    pub coupon_id: Option<i64>,
    pub code: Option<String>,
    pub amount: i64,
    pub currency: String,
    pub redemption_id: Option<i64>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
```

Source: [`src/models/order_discount.rs:4-25`](../../../../src/models/order_discount.rs#L4-L25).

### `OrderEvent` and `OrderEventKind`

```rust
pub struct OrderEvent {
    pub id: i64,
    pub order_id: i64,
    pub kind: OrderEventKind,
    pub payload: Option<serde_json::Value>,
    pub created_at: Timestamp,
}
```

Source: [`src/models/order_event.rs:38-52`](../../../../src/models/order_event.rs#L38-L52).
`OrderEventKind` is `Opened`, `Confirmed`, `Paid`, `Fulfilled`, `Void`, `Refunded`, stored in
snake case ([`src/models/order_event.rs:9-35`](../../../../src/models/order_event.rs#L9-L35)).

## 7. Events

```rust
pub struct OrderPaid {
    pub order_id: i64,
    pub grand_total: i64,
    pub currency: String,
}

pub struct OrderFulfilled {
    pub order_id: i64,
}

pub struct OrderRefunded {
    pub order_id: i64,
    pub refund_id: i64,
    pub amount: i64,
}
```

Source: [`src/events.rs:5-32`](../../../../src/events.rs#L5-L32). All three implement
`laravel::event::Event` and dispatch after the write commits.

| Event | Dispatched when |
| --- | --- |
| `OrderPaid` | Captured payments reach `grand_total` |
| `OrderFulfilled` | A paid order becomes `fulfilled` |
| `OrderRefunded` | A new `lecibangkok_refunds` row is written |

## 8. Errors

`LeciError` has 35 variants. The full contract, trigger sites, and recovery are in
`docs/errors.md`. Grouped names:

```text
Input:    InvalidValue, InvalidQuantity, InvalidAmount, InvalidCurrency, CurrencyMismatch
Lookup:   OrderNotFound, LineNotFound, PaymentNotFound, ProductNotFound, ProductInactive,
          VariantNotFound, ModifierNotFound, OutletNotFound, RegisterNotFound, ShiftNotFound
State:    InvalidStatus, EmptyOrder, RegisterOutletMismatch, ShiftRegisterMismatch,
          ShiftClosed, Overpayment, OverRefund
Owner:    MissingRecipe, MissingLedgerKey, InsufficientStock, DuplicateKey
Wrapped:  Coupon, Money, Unit, Ledger, Kitchen, Recipe, Loyalty, Outlet
Framework: Database
```

`DuplicateKey` and `InsufficientStock` are declared but never constructed. `Database` is the
fallback for any untyped `laravel::Error`
([`src/error.rs:181-214`](../../../../src/error.rs#L181-L214)).

## 9. Owner lookups used

| Owner | Calls |
| --- | --- |
| `nanasmadu` | `find_product_by_item`, `find_item_by_id`, `find_variant_by_id`, `find_modifier_by_id`, `resolve_priced` |
| `pisangambon` | `require`, `explode` |
| `manggagedong` | `fulfill`, `fulfillments_for_order`, `find_fulfillment_by_key`, `reverse_fulfillment` |
| `jambubiji` | `claim`, `apply`, `release`, `claims` |
| `jeruknipis` | `find_outlet`, `find_register`, `find_shift`, `record_cash` |
| `markisaungu` | `earn`, `redeem` |
| `nanasmuda` | `redeem`, `revoke` |

Source anchors: [`src/services/cashier/mod.rs:118-177`](../../../../src/services/cashier/mod.rs#L118-L177),
[`src/services/cashier/add_line.rs:54-98`](../../../../src/services/cashier/add_line.rs#L54-L98),
[`src/services/cashier/confirm.rs:59-74`](../../../../src/services/cashier/confirm.rs#L59-L74),
[`src/services/cashier/pay.rs:96-104`](../../../../src/services/cashier/pay.rs#L96-L104),
[`src/services/cashier/refund.rs:86-105`](../../../../src/services/cashier/refund.rs#L86-L105).
