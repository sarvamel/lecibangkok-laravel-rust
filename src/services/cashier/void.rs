use jeruknipis_laravel::{CashMovementKind, NewCashMovement, Outlets};
use laravel::db::{self, Transaction};
use laravel::model::update;
use nanasmuda_laravel::CouponEngine;

use crate::error::{LeciError, LeciResult};
use crate::models::{Order, OrderEventKind, OrderPayment, OrderStatus, PaymentMethod, PaymentStatus};
use crate::support::{normalize_text, now};

use super::{Cashier, active_discount, event, release_claims};

impl Cashier {
    /// Voids an order before it is fulfilled and releases its holds.
    ///
    /// Any captured payment is returned: cash comes out of the drawer and every
    /// payment is marked void, so a confirmed order with a partial payment is
    /// covered too. Repeating the call on a void order returns it unchanged.
    pub async fn void(&self, order_id: i64, reason: &str) -> LeciResult<Order> {
        let reason = normalize_text(reason)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Order> {
            let mut order = super::lock_order(order_id).await?;

            if order.status == OrderStatus::Void {
                return Ok(order);
            }

            if matches!(
                order.status,
                OrderStatus::Fulfilled | OrderStatus::Refunded | OrderStatus::PartiallyRefunded
            ) {
                return Err(LeciError::InvalidStatus {
                    id: order.id,
                    status: order.status.as_str().to_owned(),
                    action: "void".to_owned(),
                }
                .into());
            }

            release_claims(&order).await?;

            if let Some(discount) = active_discount(order.id).await? {
                if let Some(redemption_id) = discount.redemption_id {
                    CouponEngine::new(order.currency.clone()).revoke(redemption_id).await?;
                }

                let mut discount = discount;
                update!(discount { revoked_at: now() }).await?;
            }

            let payments = OrderPayment::query()
                .filter(OrderPayment::order_id.eq(order.id))
                .filter(OrderPayment::status.eq(PaymentStatus::Captured))
                .get()
                .await?;

            for payment in payments {
                if payment.method == PaymentMethod::Cash {
                    Outlets::new()
                        .record_cash(
                            order.shift_id,
                            NewCashMovement::new(CashMovementKind::Refund, -payment.amount)
                                .reference(format!("order:{}", order.key)),
                        )
                        .await?;
                }

                let mut payment = payment;
                update!(payment {
                    status: PaymentStatus::Void
                })
                .await?;
            }

            let voided_at = now();
            update!(order {
                status: OrderStatus::Void,
                paid_total: 0,
                change_total: 0,
                voided_at: Some(voided_at)
            })
            .await?;

            event(
                order.id,
                OrderEventKind::Void,
                Some(serde_json::json!({ "reason": reason })),
            )
            .await?;

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
