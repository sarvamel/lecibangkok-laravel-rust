use crate::support::PaymentMethodInput;

/// One refund to record.
#[derive(Clone, Debug)]
pub struct Refund {
    /// The lines to refund; `None` refunds every active line.
    pub lines: Option<Vec<i64>>,
    /// The amount to give back; `None` uses the refunded lines' totals.
    pub amount: Option<i64>,
    /// How the money is given back; defaults to cash.
    pub method: Option<PaymentMethodInput>,
    /// Why the order was refunded.
    pub reason: String,
    /// The payment that is given back, when known.
    pub payment_id: Option<i64>,
    /// A key that makes a retried refund idempotent.
    pub idempotency_key: Option<String>,
}

impl Refund {
    /// A full refund for `reason`.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            lines: None,
            amount: None,
            method: None,
            reason: reason.into(),
            payment_id: None,
            idempotency_key: None,
        }
    }

    /// Refund only these lines.
    pub fn lines(mut self, lines: impl Into<Vec<i64>>) -> Self {
        self.lines = Some(lines.into());
        self
    }

    /// Refund exactly this amount.
    pub fn amount(mut self, amount: i64) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Give the money back by this method.
    pub fn method(mut self, method: PaymentMethodInput) -> Self {
        self.method = Some(method);
        self
    }

    /// Link the refund to a payment.
    pub fn payment(mut self, payment_id: i64) -> Self {
        self.payment_id = Some(payment_id);
        self
    }

    /// Set the idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
