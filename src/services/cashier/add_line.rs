use laravel::db::{self, Transaction};
use laravel::model::create;
use nanasmadu_laravel::{Catalog, Modifier, StockMode, Variant};
use pisangambon_laravel::Recipes;

use crate::error::{LeciError, LeciResult};
use crate::models::{LineModifier, LineStatus, OrderLine, OrderStatus};
use crate::support::{AddLine, normalize_optional, now, positive};

use super::{Cashier, line, outlet, product, recalculate};

impl Cashier {
    /// Adds a product line to a draft order and recomputes the totals.
    pub async fn add_line(&self, order_id: i64, input: AddLine) -> LeciResult<OrderLine> {
        let AddLine {
            product_item_id,
            variant_id,
            quantity,
            modifier_ids,
            notes,
        } = input;
        let quantity = positive(quantity)?;
        let notes = normalize_optional(notes)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<OrderLine> {
            let order = super::lock_order(order_id).await?;

            if order.status != OrderStatus::Draft {
                return Err(LeciError::InvalidStatus {
                    id: order.id,
                    status: order.status.as_str().to_owned(),
                    action: "add a line".to_owned(),
                }
                .into());
            }

            let product = product(product_item_id).await?;

            if !product.active {
                return Err(LeciError::ProductInactive(product.id).into());
            }

            if let Some(variant_id) = variant_id {
                let variant = Variant::query()
                    .filter(Variant::id.eq(variant_id))
                    .first()
                    .await?
                    .ok_or(LeciError::VariantNotFound(variant_id))?;

                if variant.product_id != product.id || !variant.active {
                    return Err(LeciError::VariantNotFound(variant_id).into());
                }
            }

            let outlet = outlet(order.outlet_id).await?;
            let (base_price, price_currency) = Catalog::new()
                .resolve_priced(product.id, variant_id, Some(outlet.key.as_str()), order.channel)
                .await?;

            if price_currency != order.currency {
                return Err(LeciError::CurrencyMismatch {
                    expected: order.currency.clone(),
                    found: price_currency,
                }
                .into());
            }

            let mut modifiers = Vec::with_capacity(modifier_ids.len());
            let mut modifier_total = 0i64;

            for modifier_id in &modifier_ids {
                let modifier = Modifier::query()
                    .filter(Modifier::id.eq(*modifier_id))
                    .first()
                    .await?
                    .ok_or(LeciError::ModifierNotFound(*modifier_id))?;

                if !modifier.active {
                    return Err(LeciError::ModifierNotFound(modifier.id).into());
                }

                if modifier.currency != order.currency {
                    return Err(LeciError::CurrencyMismatch {
                        expected: order.currency.clone(),
                        found: modifier.currency,
                    }
                    .into());
                }

                modifier_total = modifier_total
                    .checked_add(modifier.price_delta)
                    .ok_or(LeciError::InvalidAmount(modifier.price_delta))?;
                modifiers.push(modifier);
            }

            let recipe_id = if product.stock_mode == StockMode::Prepared {
                Some(Recipes::new().require(product.item_id, variant_id, now()).await?.id)
            } else {
                None
            };

            let per_unit = base_price
                .checked_add(modifier_total)
                .ok_or(LeciError::InvalidAmount(base_price))?;
            let line_subtotal = per_unit
                .checked_mul(quantity)
                .ok_or(LeciError::InvalidAmount(per_unit))?;

            let mut stored = create!(OrderLine {
                order_id: order.id,
                product_item_id: product.item_id,
                variant_id,
                recipe_id,
                quantity,
                unit_price: base_price,
                line_subtotal,
                line_discount: 0,
                line_service: 0,
                line_tax: 0,
                line_total: line_subtotal,
                status: LineStatus::Active,
                notes,
                ..
            })
            .await?;

            for modifier in modifiers {
                create!(LineModifier {
                    line_id: stored.id,
                    modifier_id: modifier.id,
                    quantity: 1,
                    price_delta: modifier.price_delta,
                    ..
                })
                .await?;
            }

            recalculate(order.id).await?;
            stored = line(stored.id).await?;

            Ok(stored)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
