use nanasmadu_laravel::Channel;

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
