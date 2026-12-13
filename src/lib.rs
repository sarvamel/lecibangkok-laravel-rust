//! Orders, order lines, payments, refunds, and discounts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! An order moves through `draft`, `confirmed`, `paid`, and `fulfilled`, and can
//! be voided or refunded. The cashier writes payments to `lecibangkok_payments`, stock
//! movements through `jambubiji`, kitchen fulfillments through `manggagedong`,
//! coupon uses through `nanasmuda`, and loyalty points through `markisaungu`.
//!
//! ```no_run
//! use laravel::Application;
//! use lecibangkok_laravel::LecibangkokServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(LecibangkokServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod events;
mod models;
mod provider;
mod services;
mod support;

pub use error::{LeciError, LeciResult};
pub use events::{OrderFulfilled, OrderPaid, OrderRefunded};
pub use models::{
    LineModifier, LineStatus, Order, OrderDiscount, OrderEvent, OrderEventKind, OrderLine, OrderPayment, OrderRefund,
    OrderStatus, PaymentMethod, PaymentStatus, RefundStatus,
};
pub use provider::LecibangkokServiceProvider;
pub use services::cashier::Cashier;
pub use support::{
    AddLine, CashierConfig, FulfillmentResult, NewOrder, OrderTotals, Payment, PaymentMethodInput, Refund,
    ReservationMode,
};
