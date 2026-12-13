//! Cashier events dispatched after the write commits.

use laravel::event::Event;

/// An order was paid in full.
#[derive(Clone, Debug, Event)]
pub struct OrderPaid {
    /// The paid order.
    pub order_id: i64,
    /// The grand total that was paid, in minor units.
    pub grand_total: i64,
    /// The three-letter currency code.
    pub currency: String,
}

/// An order was fulfilled and its stock left the store.
#[derive(Clone, Debug, Event)]
pub struct OrderFulfilled {
    /// The fulfilled order.
    pub order_id: i64,
}

/// A refund was recorded against an order.
#[derive(Clone, Debug, Event)]
pub struct OrderRefunded {
    /// The order that was refunded.
    pub order_id: i64,
    /// The refund record.
    pub refund_id: i64,
    /// The refunded amount, in minor units.
    pub amount: i64,
}
