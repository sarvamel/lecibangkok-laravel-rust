use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::update;
use manggagedong_laravel::{FulfillOrderLine, Kitchen};
use nanasmadu_laravel::StockMode;

use crate::error::{LeciError, LeciResult};
use crate::events::OrderFulfilled;
use crate::models::{LineStatus, OrderEventKind, OrderStatus};
use crate::support::{FulfillmentResult, location, normalize_key, now};

use super::{Cashier, event, fulfillment_key, order_lines, outlet_key, product, release_claims};

impl Cashier {
    /// Fulfills a paid order and writes the stock movements it needs.
    ///
    /// Repeating the call on a fulfilled order returns the existing kitchen
    /// records without moving stock again.
    pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> LeciResult<FulfillmentResult> {
        let idempotency_key = normalize_key(idempotency_key)?;

        let outcome = db::transaction(
            async |_tx: &mut Transaction<'_>| -> laravel::Result<(FulfillmentResult, bool)> {
                let mut order = super::lock_order(order_id).await?;

                if order.status == OrderStatus::Fulfilled {
                    let fulfillments = Kitchen::new().fulfillments_for_order(order.key.as_str()).await?;

                    return Ok((FulfillmentResult { order, fulfillments }, false));
                }

                if order.status != OrderStatus::Paid {
                    return Err(LeciError::InvalidStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "fulfill".to_owned(),
                    }
                    .into());
                }

                let outlet_key = outlet_key(&order).await?;
                let ledger_location = location(&outlet_key);
                let lines = order_lines(order.id).await?;
                let mut fulfillments = Vec::new();

                release_claims(&order).await?;

                for line in lines.iter().filter(|line| line.status == LineStatus::Active) {
                    let product = product(line.product_item_id).await?;

                    match product.stock_mode {
                        StockMode::Service => {}
                        StockMode::Prepared => {
                            let recipe_id = line.recipe_id.ok_or(LeciError::MissingRecipe(line.id))?;
                            let fulfillment = Kitchen::new()
                                .fulfill(FulfillOrderLine::new(
                                    fulfillment_key(&order.key, line.id),
                                    recipe_id,
                                    order.key.clone(),
                                    line.id,
                                    outlet_key.clone(),
                                    line.quantity,
                                ))
                                .await?;
                            fulfillments.push(fulfillment);
                        }
                        StockMode::Stocked => {
                            let item = super::item(line.product_item_id).await?;
                            let ledger_item = item.ledger_key.ok_or(LeciError::MissingLedgerKey(item.id))?;
                            Ledger::new()
                                .apply(
                                    ApplyStock::new(ledger_item, ledger_location.clone(), -line.quantity, "sale")
                                        .reference(format!("order:{}", order.key))
                                        .idempotency_key(format!(
                                            "lecibangkok:sale:{}:{}:{idempotency_key}",
                                            order.key, line.id
                                        )),
                                )
                                .await?;
                        }
                    }
                }

                let fulfilled_at = now();
                update!(order {
                    status: OrderStatus::Fulfilled,
                    fulfilled_at: Some(fulfilled_at)
                })
                .await?;

                event(
                    order.id,
                    OrderEventKind::Fulfilled,
                    Some(serde_json::json!({ "idempotency_key": idempotency_key })),
                )
                .await?;

                Ok((FulfillmentResult { order, fulfillments }, true))
            },
        )
        .await;

        let (result, fulfilled) = crate::error::unpack(outcome)?;

        if fulfilled {
            OrderFulfilled {
                order_id: result.order.id,
            }
            .dispatch()
            .await?;
        }

        Ok(result)
    }
}
