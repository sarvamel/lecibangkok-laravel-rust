use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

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
