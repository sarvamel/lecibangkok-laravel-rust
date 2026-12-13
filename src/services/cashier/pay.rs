use jeruknipis_laravel::{CashMovementKind, NewCashMovement, Outlets};
use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use markisaungu_laravel::{EarnPoints, Loyalty};

use crate::error::{LeciError, LeciResult};
use crate::events::OrderPaid;
use crate::models::{OrderEventKind, OrderPayment, OrderStatus, PaymentMethod, PaymentStatus};
use crate::support::{Payment, PaymentMethodInput, normalize_currency, normalize_optional, now};

use super::{Cashier, event};

impl Cashier {
    /// Captures a payment against a confirmed order.
    ///
    /// A cash payment may exceed what the order still owes; the difference
    /// becomes change. Other methods may not overpay. The order becomes `paid`
    /// once the captured total reaches the grand total.
    pub async fn pay(&self, order_id: i64, input: Payment) -> LeciResult<OrderPayment> {
        let Payment {
            method,
            amount,
            currency,
            reference,
            idempotency_key,
        } = input;
        let amount = crate::support::amount(amount)?;
        let currency = normalize_currency(&currency)?;
        let reference = normalize_optional(reference)?;
        let idempotency_key = normalize_optional(idempotency_key)?;
        let method = payment_method(method);
        let points_rate = self.config.points_per_100_minor;

        let outcome = db::transaction(
            async |_tx: &mut Transaction<'_>| -> laravel::Result<(OrderPayment, Option<OrderPaid>)> {
                let mut order = super::lock_order(order_id).await?;

                if let Some(key) = &idempotency_key
                    && let Some(existing) = OrderPayment::query()
                        .filter(OrderPayment::idempotency_key.eq(key.as_str()))
                        .first()
                        .await?
                {
                    return Ok((existing, None));
                }

                if order.currency != currency {
                    return Err(LeciError::CurrencyMismatch {
                        expected: order.currency.clone(),
                        found: currency,
                    }
                    .into());
                }

                if order.status != OrderStatus::Confirmed {
                    return Err(LeciError::InvalidStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "take a payment".to_owned(),
                    }
                    .into());
                }

                let paid_total = captured_total(order.id).await?;
                let remaining = order
                    .grand_total
                    .checked_sub(paid_total)
                    .ok_or(LeciError::InvalidAmount(order.grand_total))?;

                if remaining <= 0 {
                    return Err(LeciError::InvalidStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "take a payment".to_owned(),
                    }
                    .into());
                }

                if amount > remaining && !method.is_cash() {
                    return Err(LeciError::Overpayment { amount, remaining }.into());
                }

                let payment = create!(OrderPayment {
                    order_id: order.id,
                    method,
                    amount,
                    currency: order.currency.clone(),
                    reference,
                    status: PaymentStatus::Captured,
                    paid_at: now(),
                    idempotency_key,
                    ..
                })
                .await?;

                if method.is_cash() {
                    Outlets::new()
                        .record_cash(
                            order.shift_id,
                            NewCashMovement::new(CashMovementKind::Sale, amount)
                                .reference(format!("order:{}", order.key)),
                        )
                        .await?;
                }

                let paid_total = paid_total.checked_add(amount).ok_or(LeciError::InvalidAmount(amount))?;

                let mut paid = None;

                if paid_total >= order.grand_total {
                    let change_total = paid_total - order.grand_total;
                    let paid_at = now();
                    let points_earned =
                        award_points(order.member_id, order.grand_total, points_rate, &order.key).await?;

                    update!(order {
                        status: OrderStatus::Paid,
                        paid_total: paid_total,
                        change_total: change_total,
                        paid_at: Some(paid_at),
                        points_earned: points_earned
                    })
                    .await?;

                    event(
                        order.id,
                        OrderEventKind::Paid,
                        Some(serde_json::json!({
                            "paid_total": paid_total,
                            "change_total": change_total,
                        })),
                    )
                    .await?;

                    paid = Some(OrderPaid {
                        order_id: order.id,
                        grand_total: order.grand_total,
                        currency: order.currency.clone(),
                    });
                } else {
                    update!(order { paid_total: paid_total }).await?;
                }

                Ok((payment, paid))
            },
        )
        .await;

        let (payment, paid) = crate::error::unpack(outcome)?;

        if let Some(paid) = paid {
            paid.dispatch().await?;
        }

        Ok(payment)
    }
}

pub(crate) fn payment_method(method: PaymentMethodInput) -> PaymentMethod {
    match method {
        PaymentMethodInput::Cash => PaymentMethod::Cash,
        PaymentMethodInput::Card => PaymentMethod::Card,
        PaymentMethodInput::Qris => PaymentMethod::Qris,
        PaymentMethodInput::Transfer => PaymentMethod::Transfer,
        PaymentMethodInput::Other => PaymentMethod::Other,
    }
}

pub(crate) async fn captured_total(order_id: i64) -> LeciResult<i64> {
    let payments = OrderPayment::query()
        .filter(OrderPayment::order_id.eq(order_id))
        .filter(OrderPayment::status.eq(PaymentStatus::Captured))
        .get()
        .await?;
    let mut total = 0i64;

    for payment in payments {
        total = total
            .checked_add(payment.amount)
            .ok_or(LeciError::InvalidAmount(payment.amount))?;
    }

    Ok(total)
}

async fn award_points(member_id: Option<i64>, grand_total: i64, rate: i64, order_key: &str) -> LeciResult<i64> {
    let Some(member_id) = member_id else {
        return Ok(0);
    };

    if rate <= 0 {
        return Ok(0);
    }

    let points = (grand_total / 100)
        .checked_mul(rate)
        .ok_or(LeciError::InvalidAmount(grand_total))?;

    if points <= 0 {
        return Ok(0);
    }

    Loyalty::new()
        .earn(
            EarnPoints::new(member_id, points, "order paid")
                .reference(format!("order:{order_key}"))
                .order_key(order_key)
                .idempotency_key(format!("lecibangkok:points:{order_key}")),
        )
        .await?;

    Ok(points)
}
