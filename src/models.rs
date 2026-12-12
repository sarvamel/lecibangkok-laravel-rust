use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use nanasmadu_laravel::Channel;
use serde::{Deserialize, Serialize};

/// Where an order is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Being built at the register.
    Draft,
    /// Confirmed and awaiting payment.
    Confirmed,
    /// Fully paid and awaiting fulfillment.
    Paid,
    /// Handed to the customer.
    Fulfilled,
    /// Some lines were refunded.
    PartiallyRefunded,
    /// Every active line was refunded.
    Refunded,
    /// Cancelled before fulfillment.
    Void,
}

impl OrderStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Confirmed => "confirmed",
            Self::Paid => "paid",
            Self::Fulfilled => "fulfilled",
            Self::PartiallyRefunded => "partially_refunded",
            Self::Refunded => "refunded",
            Self::Void => "void",
        }
    }
}

/// Whether an order line still counts toward the totals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LineStatus {
    /// Part of the order.
    Active,
    /// Removed before payment.
    Void,
    /// Refunded after payment.
    Refunded,
}

impl LineStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Void => "void",
            Self::Refunded => "refunded",
        }
    }
}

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

/// One sale at one register.
#[model(table = "lecibangkok_orders")]
pub struct Order {
    /// The primary key.
    pub id: i64,
    /// The stable order key.
    pub key: String,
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
    /// The current state.
    #[default]
    pub status: OrderStatus,
    /// Where the order is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
    /// The sum of line subtotals.
    #[default]
    pub subtotal: i64,
    /// The total discount.
    #[default]
    pub discount_total: i64,
    /// The total service charge.
    #[default]
    pub service_total: i64,
    /// The total tax.
    #[default]
    pub tax_total: i64,
    /// The rounding adjustment.
    #[default]
    pub rounding_total: i64,
    /// The amount the customer owes.
    #[default]
    pub grand_total: i64,
    /// The sum of captured payments.
    #[default]
    pub paid_total: i64,
    /// The change returned to the customer.
    #[default]
    pub change_total: i64,
    /// The loyalty points earned by the order.
    #[default]
    pub points_earned: i64,
    /// The loyalty points redeemed on the order.
    #[default]
    pub points_redeemed: i64,
    /// Free-form notes.
    pub notes: Option<String>,
    /// When the order was opened.
    pub opened_at: Timestamp,
    /// When the order was confirmed.
    pub confirmed_at: Option<Timestamp>,
    /// When the order was fully paid.
    pub paid_at: Option<Timestamp>,
    /// When the order was fulfilled.
    pub fulfilled_at: Option<Timestamp>,
    /// When the order was voided.
    pub voided_at: Option<Timestamp>,
    /// When the order was created.
    pub created_at: Timestamp,
    /// When the order was last updated.
    pub updated_at: Timestamp,
}

/// One sellable line on an order.
#[model(table = "lecibangkok_order_lines")]
pub struct OrderLine {
    /// The primary key.
    pub id: i64,
    /// The order.
    pub order_id: i64,
    /// The nanasmadu product item.
    pub product_item_id: i64,
    /// The chosen variant, when any.
    pub variant_id: Option<i64>,
    /// The pinned recipe version for prepared products.
    pub recipe_id: Option<i64>,
    /// How many units were sold.
    pub quantity: i64,
    /// The base price per unit in minor units.
    pub unit_price: i64,
    /// `unit_price` plus modifier deltas, times quantity.
    pub line_subtotal: i64,
    /// The allocated order discount.
    #[default]
    pub line_discount: i64,
    /// The allocated service charge.
    #[default]
    pub line_service: i64,
    /// The allocated tax.
    #[default]
    pub line_tax: i64,
    /// The amount the line contributes to the grand total.
    #[default]
    pub line_total: i64,
    /// Whether the line still counts.
    #[default]
    pub status: LineStatus,
    /// Free-form notes.
    pub notes: Option<String>,
    /// When the line was created.
    pub created_at: Timestamp,
    /// When the line was last updated.
    pub updated_at: Timestamp,
}

/// A modifier chosen for an order line.
#[model(table = "lecibangkok_line_modifiers")]
pub struct LineModifier {
    /// The primary key.
    pub id: i64,
    /// The order line.
    pub line_id: i64,
    /// The nanasmadu modifier.
    pub modifier_id: i64,
    /// How many were selected.
    #[default]
    pub quantity: i64,
    /// The price change in minor units.
    pub price_delta: i64,
    /// When the choice was created.
    pub created_at: Timestamp,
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

/// A coupon applied to an order.
#[model(table = "lecibangkok_order_discounts")]
pub struct OrderDiscount {
    /// The primary key.
    pub id: i64,
    /// The order.
    pub order_id: i64,
    /// The nanasmuda coupon, when the code resolved to one.
    pub coupon_id: Option<i64>,
    /// The normalized code.
    pub code: Option<String>,
    /// The discount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// The nanasmuda redemption that recorded the use.
    pub redemption_id: Option<i64>,
    /// When the discount was revoked.
    pub revoked_at: Option<Timestamp>,
    /// When the discount was created.
    pub created_at: Timestamp,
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
