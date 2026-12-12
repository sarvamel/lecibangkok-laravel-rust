/// The order after fulfillment and the kitchen records it wrote.
#[derive(Clone, Debug)]
pub struct FulfillmentResult {
    /// The fulfilled order.
    pub order: crate::Order,
    /// The kitchen fulfillments for prepared lines.
    pub fulfillments: Vec<manggagedong_laravel::Fulfillment>,
}
