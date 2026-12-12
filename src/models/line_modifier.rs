use laravel::model::model;
use laravel::time::Timestamp;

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
