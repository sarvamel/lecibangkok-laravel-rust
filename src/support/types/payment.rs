use crate::support::PaymentMethodInput;

/// One payment to capture.
#[derive(Clone, Debug)]
pub struct Payment {
    /// How the customer paid.
    pub method: PaymentMethodInput,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried payment idempotent.
    pub idempotency_key: Option<String>,
}

impl Payment {
    /// A payment of `amount` by `method`.
    pub fn new(method: PaymentMethodInput, amount: i64, currency: impl Into<String>) -> Self {
        Self {
            method,
            amount,
            currency: currency.into(),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Set the idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
