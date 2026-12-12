use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use nanasmuda_laravel::{AppliedDiscount, CouponEngine, Money, Redeemer, Redemption};

use crate::error::{LeciError, LeciResult};
use crate::models::{LineStatus, OrderDiscount, OrderStatus};
use crate::support::now;

use super::{Cashier, active_discount, order_lines, recalculate};

impl Cashier {
    /// Redeems a coupon against a draft order and recomputes the totals.
    ///
    /// A previous active discount is revoked first, so a draft order carries at
    /// most one coupon.
    pub async fn apply_coupon(
        &self,
        order_id: i64,
        code: &str,
        redeemer: Option<Redeemer>,
    ) -> LeciResult<AppliedDiscount> {
        let code = code.trim().to_ascii_uppercase();

        if code.is_empty() {
            return Err(LeciError::InvalidValue { value: code });
        }

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<AppliedDiscount> {
            let order = super::lock_order(order_id).await?;

            if order.status != OrderStatus::Draft {
                return Err(LeciError::InvalidStatus {
                    id: order.id,
                    status: order.status.as_str().to_owned(),
                    action: "apply a coupon".to_owned(),
                }
                .into());
            }

            let mut subtotal = 0i64;

            for line in order_lines(order.id)
                .await?
                .into_iter()
                .filter(|line| line.status == LineStatus::Active)
            {
                subtotal = subtotal
                    .checked_add(line.line_subtotal)
                    .ok_or(LeciError::InvalidAmount(line.line_subtotal))?;
            }

            if subtotal <= 0 {
                return Err(LeciError::EmptyOrder(order.id).into());
            }

            let engine = CouponEngine::new(order.currency.clone());

            if let Some(previous) = active_discount(order.id).await? {
                if let Some(redemption_id) = previous.redemption_id {
                    engine.revoke(redemption_id).await?;
                }

                let mut previous = previous;
                update!(previous { revoked_at: now() }).await?;
            }

            let fallback = Redeemer::new("order", order.id);
            let applied = engine
                .redeem(
                    &code,
                    &Money::new(subtotal, order.currency.clone()),
                    Some(redeemer.as_ref().unwrap_or(&fallback)),
                )
                .await?;
            let redemption = Redemption::query()
                .filter(Redemption::coupon_id.eq(applied.coupon_id))
                .filter(Redemption::revoked_at.is_null())
                .order_by(Redemption::id.desc())
                .first()
                .await?;

            create!(OrderDiscount {
                order_id: order.id,
                coupon_id: Some(applied.coupon_id),
                code: Some(applied.code.clone()),
                amount: applied.discount,
                currency: applied.currency.clone(),
                redemption_id: redemption.map(|redemption| redemption.id),
                revoked_at: None,
                ..
            })
            .await?;

            recalculate(order.id).await?;

            Ok(applied)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
