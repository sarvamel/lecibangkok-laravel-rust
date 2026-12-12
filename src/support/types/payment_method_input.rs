use serde::{Deserialize, Serialize};

/// A payment method accepted by [`Payment`](super::Payment).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethodInput {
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

impl PaymentMethodInput {
    /// The stored method name.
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
