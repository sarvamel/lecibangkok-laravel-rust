use dukupalembang_laravel::{Currency, Money, Rounding};
use laravel::time::Timestamp;
use nanasmadu_laravel::Channel;
use serde::{Deserialize, Serialize};

use crate::error::{LeciError, LeciResult};

const MAX_KEY_BYTES: usize = 150;
const MAX_TEXT_BYTES: usize = 255;

/// How the cashier holds stock between confirmation and fulfillment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReservationMode {
    /// Hold nothing; stock moves only at fulfillment.
    #[default]
    None,
    /// Claim stock for the order at confirmation.
    Claim,
}

/// Cashier behavior that is not stored on the order.
#[derive(Clone, Copy, Debug)]
pub struct CashierConfig {
    /// Whether confirmation claims stock.
    pub reservation_mode: ReservationMode,
    /// How long a claim stays open, in seconds.
    pub hold_seconds: i64,
    /// Loyalty points awarded per 100 minor units paid; `0` disables earning.
    pub points_per_100_minor: i64,
}

impl Default for CashierConfig {
    fn default() -> Self {
        Self {
            reservation_mode: ReservationMode::None,
            hold_seconds: 900,
            points_per_100_minor: 0,
        }
    }
}

/// The values needed to open an order.
#[derive(Clone, Debug)]
pub struct NewOrder {
    /// The jeruknipis outlet.
    pub outlet_id: i64,
    /// The jeruknipis register.
    pub register_id: i64,
    /// The jeruknipis shift.
    pub shift_id: i64,
    /// The customer contact, when known.
    pub customer_contact_id: Option<i64>,
    /// The loyalty member, when enrolled.
    pub member_id: Option<i64>,
    /// Where the order is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl NewOrder {
    /// A draft order at `outlet_id`.
    pub fn new(outlet_id: i64, register_id: i64, shift_id: i64, channel: Channel, currency: impl Into<String>) -> Self {
        Self {
            outlet_id,
            register_id,
            shift_id,
            customer_contact_id: None,
            member_id: None,
            channel,
            currency: currency.into(),
            notes: None,
        }
    }

    /// Attach the customer contact.
    pub fn customer(mut self, contact_id: i64) -> Self {
        self.customer_contact_id = Some(contact_id);
        self
    }

    /// Attach the loyalty member.
    pub fn member(mut self, member_id: i64) -> Self {
        self.member_id = Some(member_id);
        self
    }

    /// Attach notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

/// One line to add to a draft order.
#[derive(Clone, Debug)]
pub struct AddLine {
    /// The nanasmadu product item.
    pub product_item_id: i64,
    /// The chosen variant, when any.
    pub variant_id: Option<i64>,
    /// How many units to sell.
    pub quantity: i64,
    /// The selected modifiers.
    pub modifier_ids: Vec<i64>,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl AddLine {
    /// `quantity` units of a product.
    pub fn new(product_item_id: i64, quantity: i64) -> Self {
        Self {
            product_item_id,
            variant_id: None,
            quantity,
            modifier_ids: Vec::new(),
            notes: None,
        }
    }

    /// Sell a specific variant.
    pub fn variant(mut self, variant_id: i64) -> Self {
        self.variant_id = Some(variant_id);
        self
    }

    /// Select modifiers.
    pub fn modifiers(mut self, modifier_ids: impl Into<Vec<i64>>) -> Self {
        self.modifier_ids = modifier_ids.into();
        self
    }

    /// Attach notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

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

/// A payment method accepted by [`Payment`].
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

/// The order totals the cashier computed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderTotals {
    /// The sum of line subtotals.
    pub subtotal: i64,
    /// The total discount.
    pub discount_total: i64,
    /// The total service charge.
    pub service_total: i64,
    /// The total tax.
    pub tax_total: i64,
    /// The rounding adjustment.
    pub rounding_total: i64,
    /// The amount the customer owes.
    pub grand_total: i64,
    /// The sum of captured payments.
    pub paid_total: i64,
    /// The change returned to the customer.
    pub change_total: i64,
}

/// The order after fulfillment and the kitchen records it wrote.
#[derive(Clone, Debug)]
pub struct FulfillmentResult {
    /// The fulfilled order.
    pub order: crate::Order,
    /// The kitchen fulfillments for prepared lines.
    pub fulfillments: Vec<manggagedong_laravel::Fulfillment>,
}

pub(crate) fn normalize_key(value: &str) -> LeciResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(LeciError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_text(value: &str) -> LeciResult<String> {
    let text = value.trim();

    if text.is_empty() || text.len() > MAX_TEXT_BYTES {
        return Err(LeciError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(text.to_owned())
}

pub(crate) fn normalize_optional(value: Option<String>) -> LeciResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let text = value.trim();

    if text.is_empty() {
        return Ok(None);
    }

    if text.len() > MAX_TEXT_BYTES {
        return Err(LeciError::InvalidValue { value: text.to_owned() });
    }

    Ok(Some(text.to_owned()))
}

pub(crate) fn normalize_currency(value: &str) -> LeciResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| LeciError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}

pub(crate) fn currency(code: &str) -> Currency {
    Currency::new(code, 0).expect("stored currency codes are valid")
}

pub(crate) fn money(amount: i64, code: &str) -> Money {
    Money::new(amount, currency(code))
}

pub(crate) fn positive(value: i64) -> LeciResult<i64> {
    if value <= 0 {
        return Err(LeciError::InvalidQuantity(value));
    }

    Ok(value)
}

pub(crate) fn amount(value: i64) -> LeciResult<i64> {
    if value <= 0 {
        return Err(LeciError::InvalidAmount(value));
    }

    Ok(value)
}

pub(crate) fn location(outlet_key: &str) -> String {
    format!("outlet:{outlet_key}")
}

pub(crate) fn mul_bps(value: i64, basis_points: i64, code: &str) -> LeciResult<i64> {
    let money = money(value, code);

    Ok(money.mul_bps(basis_points, Rounding::HalfUp)?.amount())
}

pub(crate) fn allocate(total: i64, weights: &[i64], code: &str) -> LeciResult<Vec<i64>> {
    let parts = money(total, code).allocate(weights)?;

    Ok(parts.into_iter().map(|part| part.amount()).collect())
}

pub(crate) fn now() -> Timestamp {
    laravel::now().into()
}
