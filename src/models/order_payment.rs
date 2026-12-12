use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How a customer paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    /// Physical cash.
    Cash,
    /// A card terminal.
    Card,
    /// A QR payment.
    Qris,
    /// A bank transfer.
    Transfer,
    /// Anything else.
    Other,
}

impl PaymentMethod {
    /// The name stored in the `method` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::Card => "card",
            Self::Qris => "qris",
            Self::Transfer => "transfer",
            Self::Other => "other",
        }
    }

    /// Whether the method moves the cash drawer.
    pub const fn is_cash(self) -> bool {
        matches!(self, Self::Cash)
    }
}

/// Whether a payment still stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    /// Money was taken.
    Captured,
    /// The payment was cancelled.
    Void,
    /// The payment was given back.
    Refunded,
}

impl PaymentStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Captured => "captured",
            Self::Void => "void",
            Self::Refunded => "refunded",
        }
    }
}

/// One payment against an order.
#[model(table = "lecibangkok_payments")]
pub struct OrderPayment {
    /// The primary key.
    pub id: i64,
    /// The order.
    pub order_id: i64,
    /// How the customer paid.
    pub method: PaymentMethod,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
    /// The current state.
    #[default]
    pub status: PaymentStatus,
    /// When the money was taken.
    pub paid_at: Timestamp,
    /// A key that makes a retried payment idempotent.
    pub idempotency_key: Option<String>,
    /// When the payment was created.
    pub created_at: Timestamp,
}
