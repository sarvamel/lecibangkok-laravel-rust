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
