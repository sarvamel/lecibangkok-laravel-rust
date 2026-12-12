/// How the cashier holds stock between confirmation and fulfillment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReservationMode {
    /// Hold nothing; stock moves only at fulfillment.
    #[default]
    None,
    /// Claim stock for the order at confirmation.
    Claim,
}
