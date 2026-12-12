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
