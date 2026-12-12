use crate::support::ReservationMode;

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
