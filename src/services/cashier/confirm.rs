use std::time::Duration;

use jambubiji_laravel::{ClaimStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{LeciError, LeciResult};
use crate::models::{Order, OrderEventKind, OrderStatus};
use crate::support::{ReservationMode, normalize_key, now};

use super::{Cashier, event, order_lines, outlet_key, recalculate, requirements};

impl Cashier {
    /// Confirms a draft order and optionally claims the stock it needs.
    ///
    /// Repeating the call on a confirmed order returns it unchanged.
    pub async fn confirm(&self, order_id: i64, idempotency_key: &str) -> LeciResult<Order> {
        let idempotency_key = normalize_key(idempotency_key)?;
        let mode = self.config.reservation_mode;
        let hold_seconds = self.config.hold_seconds.max(1);

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Order> {
            let mut order = super::lock_order(order_id).await?;

            if order.status == OrderStatus::Confirmed {
                return Ok(order);
            }

            if order.status != OrderStatus::Draft {
                return Err(LeciError::InvalidStatus {
                    id: order.id,
                    status: order.status.as_str().to_owned(),
                    action: "confirm".to_owned(),
                }
                .into());
            }

            let lines = order_lines(order.id).await?;

            if lines
                .iter()
                .all(|line| line.status != crate::models::LineStatus::Active)
            {
                return Err(LeciError::EmptyOrder(order.id).into());
            }

            recalculate(order.id).await?;

            if mode == ReservationMode::Claim {
                let outlet_key = outlet_key(&order).await?;
                let starts_at = now();
                let ends_at = starts_at
                    .checked_add(Duration::from_secs(u64::try_from(hold_seconds).unwrap_or(900)))
                    .map_err(|_| LeciError::InvalidValue {
                        value: hold_seconds.to_string(),
                    })?;
                let owner = format!("order:{}", order.key);

                for requirement in requirements(&lines, &outlet_key).await? {
                    Ledger::new()
                        .claim(
                            ClaimStock::new(
                                requirement.item,
                                requirement.location,
                                requirement.quantity,
                                starts_at,
                                ends_at,
                                owner.clone(),
                            )
                            .reference(owner.clone())
                            .idempotency_key(format!("lecibangkok:claim:{}:{idempotency_key}", order.key)),
                        )
                        .await?;
                }
            }

            let confirmed_at = now();
            update!(order {
                status: OrderStatus::Confirmed,
                confirmed_at: Some(confirmed_at)
            })
            .await?;

            event(
                order.id,
                OrderEventKind::Confirmed,
                Some(serde_json::json!({ "idempotency_key": idempotency_key })),
            )
            .await?;

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
