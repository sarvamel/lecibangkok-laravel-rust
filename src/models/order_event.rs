use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// A state change on an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderEventKind {
    /// The order was opened.
    Opened,
    /// The order was confirmed.
    Confirmed,
    /// The order was fully paid.
    Paid,
    /// The order was fulfilled.
    Fulfilled,
    /// The order was voided.
    Void,
    /// Some or all of the order was refunded.
    Refunded,
}

impl OrderEventKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Confirmed => "confirmed",
            Self::Paid => "paid",
            Self::Fulfilled => "fulfilled",
            Self::Void => "void",
            Self::Refunded => "refunded",
        }
    }
}

/// One state change on an order.
#[model(table = "lecibangkok_order_events")]
pub struct OrderEvent {
    /// The primary key.
    pub id: i64,
    /// The order.
    pub order_id: i64,
    /// What happened.
    #[default]
    pub kind: OrderEventKind,
    /// Extra structured detail.
    pub payload: Option<serde_json::Value>,
    /// When it happened.
    pub created_at: Timestamp,
}
