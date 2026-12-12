use laravel::model::model;
use laravel::time::Timestamp;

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
