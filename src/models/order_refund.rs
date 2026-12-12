use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a refund is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RefundStatus {
    /// Recorded but not paid out.
    Pending,
    /// Paid out.
    Done,
    /// Cancelled.
    Void,
}

impl RefundStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Void => "void",
        }
    }
}

/// One refund against an order.
#[model(table = "lecibangkok_refunds")]
pub struct OrderRefund {
    /// The primary key.
    pub id: i64,
    /// The order.
    pub order_id: i64,
    /// The payment that is given back, when known.
    pub payment_id: Option<i64>,
    /// The amount in minor units.
    pub amount: i64,
    /// Why the order was refunded.
    pub reason: String,
    /// The current state.
    #[default]
    pub status: RefundStatus,
    /// When the money was given back.
    pub refunded_at: Option<Timestamp>,
    /// A key that makes a retried refund idempotent.
    pub idempotency_key: Option<String>,
    /// When the refund was created.
    pub created_at: Timestamp,
}
