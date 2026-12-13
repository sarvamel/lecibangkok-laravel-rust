use jambubiji_laravel::{ApplyStock, Ledger};
use jeruknipis_laravel::{CashMovementKind, NewCashMovement, Outlets};
use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use manggagedong_laravel::Kitchen;
use markisaungu_laravel::{Loyalty, RedeemPoints};
use nanasmadu_laravel::StockMode;
use nanasmuda_laravel::CouponEngine;

use crate::error::{LeciError, LeciResult};
use crate::events::OrderRefunded;
use crate::models::{
    LineStatus, OrderEventKind, OrderLine, OrderPayment, OrderRefund, OrderStatus, PaymentMethod, RefundStatus,
};
use crate::support::{Refund, amount as positive_amount, location, normalize_optional, normalize_text, now};

use super::{Cashier, active_discount, event, order_lines, outlet_key, product};

impl Cashier {
    /// Refunds all or some lines of a paid order.
    ///
    /// Prepared lines are reversed in the kitchen, stocked lines return to the
    /// ledger, an active coupon is revoked on a full refund, and cash comes out
    /// of the drawer. Repeating an idempotency key returns the existing refund.
    pub async fn refund(&self, order_id: i64, input: Refund) -> LeciResult<OrderRefund> {
        let Refund {
            lines,
            amount,
            method,
            reason,
            payment_id,
            idempotency_key,
        } = input;
        let reason = normalize_text(&reason)?;
        let idempotency_key = normalize_optional(idempotency_key)?;
        let requested = amount;

        let outcome = db::transaction(
            async |_tx: &mut Transaction<'_>| -> laravel::Result<(OrderRefund, bool)> {
                let mut order = super::lock_order(order_id).await?;

                if let Some(key) = &idempotency_key
                    && let Some(existing) = OrderRefund::query()
                        .filter(OrderRefund::idempotency_key.eq(key.as_str()))
                        .first()
                        .await?
                {
                    return Ok((existing, false));
                }

                if !matches!(
                    order.status,
                    OrderStatus::Paid | OrderStatus::Fulfilled | OrderStatus::PartiallyRefunded
                ) {
                    return Err(LeciError::InvalidStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "refund".to_owned(),
                    }
                    .into());
                }

                let selected = select_lines(&order, lines).await?;
                let line_total = selected
                    .iter()
                    .try_fold(0i64, |total, line| total.checked_add(line.line_total))
                    .ok_or(LeciError::InvalidAmount(order.grand_total))?;
                let amount = match requested {
                    Some(amount) => positive_amount(amount)?,
                    None => line_total,
                };
                let refunded = refunded_total(order.id).await?;
                let refundable = order
                    .paid_total
                    .checked_sub(refunded)
                    .ok_or(LeciError::InvalidAmount(order.paid_total))?;

                if amount > refundable {
                    return Err(LeciError::OverRefund {
                        amount,
                        remaining: refundable,
                    }
                    .into());
                }

                let payment = match payment_id {
                    Some(payment_id) => {
                        let payment = OrderPayment::query()
                            .filter(OrderPayment::id.eq(payment_id))
                            .first()
                            .await?
                            .ok_or(LeciError::PaymentNotFound(payment_id))?;

                        if payment.order_id != order.id {
                            return Err(LeciError::PaymentNotFound(payment_id).into());
                        }

                        Some(payment)
                    }
                    None => None,
                };
                let method = method
                    .map(super::pay::payment_method)
                    .or_else(|| payment.as_ref().map(|payment| payment.method))
                    .unwrap_or(PaymentMethod::Cash);
                let refund = create!(OrderRefund {
                    order_id: order.id,
                    payment_id: payment.as_ref().map(|payment| payment.id),
                    amount,
                    reason,
                    status: RefundStatus::Done,
                    refunded_at: Some(now()),
                    idempotency_key,
                    ..
                })
                .await?;

                let outlet_key = outlet_key(&order).await?;
                let ledger_location = location(&outlet_key);
                let fulfilled = order.fulfilled_at.is_some();

                for line in &selected {
                    reverse_line(&order, line, refund.id, &ledger_location, fulfilled).await?;
                    let mut line = line.clone();
                    update!(line {
                        status: LineStatus::Refunded
                    })
                    .await?;
                }

                let remaining_active = order_lines(order.id)
                    .await?
                    .into_iter()
                    .filter(|line| line.status == LineStatus::Active)
                    .count();

                if remaining_active == 0 {
                    if let Some(discount) = active_discount(order.id).await? {
                        if let Some(redemption_id) = discount.redemption_id {
                            CouponEngine::new(order.currency.clone()).revoke(redemption_id).await?;
                        }

                        let mut discount = discount;
                        update!(discount { revoked_at: now() }).await?;
                    }

                    reverse_points(&order).await?;
                }

                if method == PaymentMethod::Cash {
                    Outlets::new()
                        .record_cash(
                            order.shift_id,
                            NewCashMovement::new(CashMovementKind::Refund, -amount)
                                .reference(format!("order:{}", order.key)),
                        )
                        .await?;
                }

                let refunded_total = refunded.checked_add(amount).ok_or(LeciError::InvalidAmount(amount))?;
                let status = if remaining_active == 0 || refunded_total >= order.paid_total {
                    OrderStatus::Refunded
                } else {
                    OrderStatus::PartiallyRefunded
                };

                update!(order { status: status }).await?;

                event(
                    order.id,
                    OrderEventKind::Refunded,
                    Some(serde_json::json!({
                        "refund_id": refund.id,
                        "amount": amount,
                    })),
                )
                .await?;

                Ok((refund, true))
            },
        )
        .await;

        let (refund, recorded) = crate::error::unpack(outcome)?;

        if recorded {
            OrderRefunded {
                order_id: refund.order_id,
                refund_id: refund.id,
                amount: refund.amount,
            }
            .dispatch()
            .await?;
        }

        Ok(refund)
    }
}

async fn select_lines(order: &crate::models::Order, lines: Option<Vec<i64>>) -> LeciResult<Vec<OrderLine>> {
    let all = order_lines(order.id).await?;
    let active: Vec<OrderLine> = all
        .into_iter()
        .filter(|line| line.status == LineStatus::Active)
        .collect();

    let Some(ids) = lines else {
        if active.is_empty() {
            return Err(LeciError::EmptyOrder(order.id));
        }

        return Ok(active);
    };

    if ids.is_empty() {
        return Err(LeciError::EmptyOrder(order.id));
    }

    let mut selected = Vec::with_capacity(ids.len());

    for id in ids {
        let line = active
            .iter()
            .find(|line| line.id == id)
            .cloned()
            .ok_or(LeciError::LineNotFound(id))?;
        selected.push(line);
    }

    Ok(selected)
}

async fn refunded_total(order_id: i64) -> LeciResult<i64> {
    let refunds = OrderRefund::query()
        .filter(OrderRefund::order_id.eq(order_id))
        .filter(OrderRefund::status.eq(RefundStatus::Done))
        .get()
        .await?;
    let mut total = 0i64;

    for refund in refunds {
        total = total
            .checked_add(refund.amount)
            .ok_or(LeciError::InvalidAmount(refund.amount))?;
    }

    Ok(total)
}

async fn reverse_line(
    order: &crate::models::Order,
    line: &OrderLine,
    refund_id: i64,
    ledger_location: &str,
    fulfilled: bool,
) -> LeciResult<()> {
    if !fulfilled {
        return Ok(());
    }

    let product = product(line.product_item_id).await?;

    match product.stock_mode {
        StockMode::Service => {}
        StockMode::Prepared => {
            let key = super::fulfillment_key(&order.key, line.id);
            let fulfillment = Kitchen::new().find_fulfillment_by_key(&key).await?;

            if let Some(fulfillment) = fulfillment {
                Kitchen::new().reverse_fulfillment(fulfillment.id).await?;
            }
        }
        StockMode::Stocked => {
            let item = super::item(line.product_item_id).await?;
            let ledger_item = item.ledger_key.ok_or(LeciError::MissingLedgerKey(item.id))?;
            Ledger::new()
                .apply(
                    ApplyStock::new(ledger_item, ledger_location.to_owned(), line.quantity, "refund")
                        .reference(format!("order:{}", order.key))
                        .idempotency_key(format!("lecibangkok:refund:{refund_id}:{}", line.id)),
                )
                .await?;
        }
    }

    Ok(())
}

async fn reverse_points(order: &crate::models::Order) -> LeciResult<()> {
    let Some(member_id) = order.member_id else {
        return Ok(());
    };

    if order.points_earned <= 0 {
        return Ok(());
    }

    Loyalty::new()
        .redeem(
            RedeemPoints::new(member_id, order.points_earned, "order refunded")
                .reference(format!("order:{}", order.key))
                .order_key(order.key.clone())
                .idempotency_key(format!("lecibangkok:points-refund:{}", order.key)),
        )
        .await?;

    Ok(())
}
