//! The cashier: orders, payments, fulfillment, and refunds.

mod add_line;
mod apply_coupon;
mod confirm;
mod find;
mod fulfill;
mod open;
mod pay;
mod refund;
mod void;

use std::collections::BTreeMap;

use jambubiji_laravel::{ClaimQuery, ClaimStatus, Ledger};
use jeruknipis_laravel::{Outlet, Outlets, ShiftStatus};
use laravel::model::{create, update};
use nanasmadu_laravel::{Catalog, Item, ItemId, Product, StockMode};
use pisangambon_laravel::Recipes;

use crate::error::{LeciError, LeciResult};
use crate::models::{LineModifier, LineStatus, Order, OrderDiscount, OrderEvent, OrderEventKind, OrderLine};
use crate::support::{CashierConfig, OrderTotals, ReservationMode, location, mul_bps};

/// Opens orders, takes payments, fulfills them, and refunds them.
#[derive(Clone, Copy, Debug)]
pub struct Cashier {
    config: CashierConfig,
}

impl Default for Cashier {
    fn default() -> Self {
        Self::new()
    }
}

impl Cashier {
    /// A cashier that moves stock only at fulfillment.
    pub fn new() -> Self {
        Self {
            config: CashierConfig::default(),
        }
    }

    /// A cashier with explicit behavior.
    pub fn with_config(config: CashierConfig) -> Self {
        Self { config }
    }

    /// A cashier that claims stock at confirmation.
    pub fn with_reservation(mode: ReservationMode) -> Self {
        Self {
            config: CashierConfig {
                reservation_mode: mode,
                ..CashierConfig::default()
            },
        }
    }

    /// The cashier behavior.
    pub fn config(&self) -> CashierConfig {
        self.config
    }
}

/// One ledger movement a line needs.
#[derive(Clone, Debug)]
pub(crate) struct Requirement {
    /// The ledger item key.
    pub item: String,
    /// The ledger location key.
    pub location: String,
    /// The base quantity to hold, consume, or return.
    pub quantity: i64,
}

pub(crate) async fn order(order_id: i64) -> LeciResult<Order> {
    Order::query()
        .filter(Order::id.eq(order_id))
        .first()
        .await?
        .ok_or(LeciError::OrderNotFound(order_id))
}

pub(crate) async fn lock_order(order_id: i64) -> LeciResult<Order> {
    Order::query()
        .filter(Order::id.eq(order_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(LeciError::OrderNotFound(order_id))
}

pub(crate) async fn order_lines(order_id: i64) -> LeciResult<Vec<OrderLine>> {
    Ok(OrderLine::query()
        .filter(OrderLine::order_id.eq(order_id))
        .order_by(OrderLine::id)
        .get()
        .await?)
}

pub(crate) async fn line(line_id: i64) -> LeciResult<OrderLine> {
    OrderLine::query()
        .filter(OrderLine::id.eq(line_id))
        .first()
        .await?
        .ok_or(LeciError::LineNotFound(line_id))
}

pub(crate) async fn line_modifiers(line_id: i64) -> LeciResult<Vec<LineModifier>> {
    Ok(LineModifier::query()
        .filter(LineModifier::line_id.eq(line_id))
        .order_by(LineModifier::id)
        .get()
        .await?)
}

pub(crate) async fn product(item_id: i64) -> LeciResult<Product> {
    Catalog::new()
        .find_product_by_item(item_id)
        .await
        .map_err(|error| LeciError::Database(error.into()))?
        .ok_or(LeciError::ProductNotFound(item_id))
}

pub(crate) async fn item(item_id: i64) -> LeciResult<Item> {
    Catalog::new()
        .find_item_by_id(ItemId::new(item_id))
        .await
        .map_err(|error| LeciError::Database(error.into()))?
        .ok_or(LeciError::ProductNotFound(item_id))
}

pub(crate) async fn outlet(outlet_id: i64) -> LeciResult<Outlet> {
    Outlets::new()
        .find_outlet(outlet_id)
        .await?
        .ok_or(LeciError::OutletNotFound(outlet_id))
}

pub(crate) async fn outlet_key(order: &Order) -> LeciResult<String> {
    Ok(outlet(order.outlet_id).await?.key)
}

pub(crate) async fn validate_register_and_shift(outlet_id: i64, register_id: i64, shift_id: i64) -> LeciResult<Outlet> {
    let outlets = Outlets::new();
    let outlet = outlets
        .find_outlet(outlet_id)
        .await?
        .ok_or(LeciError::OutletNotFound(outlet_id))?;
    let register = outlets
        .find_register(register_id)
        .await?
        .ok_or(LeciError::RegisterNotFound(register_id))?;

    if register.outlet_id != outlet.id {
        return Err(LeciError::RegisterOutletMismatch {
            register: register.id,
            outlet: outlet.id,
        });
    }

    let shift = outlets
        .find_shift(shift_id)
        .await?
        .ok_or(LeciError::ShiftNotFound(shift_id))?;

    if shift.register_id != register.id || shift.outlet_id != outlet.id {
        return Err(LeciError::ShiftRegisterMismatch {
            shift: shift.id,
            register: register.id,
        });
    }

    if shift.status != ShiftStatus::Open {
        return Err(LeciError::ShiftClosed(shift.id));
    }

    Ok(outlet)
}

pub(crate) async fn event(
    order_id: i64,
    kind: OrderEventKind,
    payload: Option<serde_json::Value>,
) -> laravel::Result<()> {
    create!(OrderEvent {
        order_id,
        kind,
        payload,
        ..
    })
    .await?;

    Ok(())
}

pub(crate) async fn active_discount(order_id: i64) -> LeciResult<Option<OrderDiscount>> {
    Ok(OrderDiscount::query()
        .filter(OrderDiscount::order_id.eq(order_id))
        .filter(OrderDiscount::revoked_at.is_null())
        .order_by(OrderDiscount::id.desc())
        .first()
        .await?)
}

/// The stable kitchen key for one order line.
pub(crate) fn fulfillment_key(order_key: &str, line_id: i64) -> String {
    format!("lecibangkok:{}:{}", order_key, line_id)
}

/// Releases every open stock claim an order holds.
pub(crate) async fn release_claims(order: &Order) -> LeciResult<()> {
    let owner = format!("order:{}", order.key);
    let claims = Ledger::new()
        .claims(ClaimQuery::new().owner(owner).status(ClaimStatus::Held).limit(100))
        .await?;

    for claim in claims {
        Ledger::new().release(claim.id).await?;
    }

    Ok(())
}

/// Recomputes line allocations and the order totals.
pub(crate) async fn recalculate(order_id: i64) -> LeciResult<OrderTotals> {
    let mut order = order(order_id).await?;
    let outlet = outlet(order.outlet_id).await?;
    let active: Vec<OrderLine> = order_lines(order_id)
        .await?
        .into_iter()
        .filter(|line| line.status == LineStatus::Active)
        .collect();
    let mut subtotal = 0i64;

    for line in &active {
        subtotal = subtotal
            .checked_add(line.line_subtotal)
            .ok_or(LeciError::InvalidAmount(line.line_subtotal))?;
    }

    let discount_total = active_discount(order_id).await?.map_or(0, |discount| discount.amount);
    let weights: Vec<i64> = active.iter().map(|line| line.line_subtotal.max(0)).collect();
    let allocations = if discount_total > 0 && !weights.is_empty() {
        crate::support::allocate(discount_total, &weights, &order.currency)?
    } else {
        vec![0; active.len()]
    };

    let mut service_total = 0i64;
    let mut tax_total = 0i64;
    let mut grand_total = 0i64;

    for (index, line) in active.into_iter().enumerate() {
        let mut line = line;
        let product = product(line.product_item_id).await?;
        let discount = allocations[index];
        let net = line
            .line_subtotal
            .checked_sub(discount)
            .ok_or(LeciError::InvalidAmount(line.line_subtotal))?;
        let service = if product.service_chargeable {
            mul_bps(net, outlet.service_charge_bps, &order.currency)?
        } else {
            0
        };
        let tax_base = net.checked_add(service).ok_or(LeciError::InvalidAmount(net))?;
        let tax = if product.taxable {
            mul_bps(tax_base, outlet.tax_rate_bps, &order.currency)?
        } else {
            0
        };
        let total = net
            .checked_add(service)
            .and_then(|value| value.checked_add(tax))
            .ok_or(LeciError::InvalidAmount(net))?;

        service_total = service_total
            .checked_add(service)
            .ok_or(LeciError::InvalidAmount(service))?;
        tax_total = tax_total.checked_add(tax).ok_or(LeciError::InvalidAmount(tax))?;
        grand_total = grand_total.checked_add(total).ok_or(LeciError::InvalidAmount(total))?;

        update!(line {
            line_discount: discount,
            line_service: service,
            line_tax: tax,
            line_total: total
        })
        .await?;
    }

    let rounding_total = 0i64;
    let grand_total = grand_total
        .checked_add(rounding_total)
        .ok_or(LeciError::InvalidAmount(grand_total))?;
    let change_total = order.paid_total.saturating_sub(grand_total).max(0);
    let paid_total = order.paid_total;

    update!(order {
        subtotal: subtotal,
        discount_total: discount_total,
        service_total: service_total,
        tax_total: tax_total,
        rounding_total: rounding_total,
        grand_total: grand_total,
        change_total: change_total
    })
    .await?;

    Ok(OrderTotals {
        subtotal,
        discount_total,
        service_total,
        tax_total,
        rounding_total,
        grand_total,
        paid_total,
        change_total,
    })
}

/// The ledger movements the active lines need at the outlet.
pub(crate) async fn requirements(lines: &[OrderLine], outlet_key: &str) -> LeciResult<Vec<Requirement>> {
    let ledger_location = location(outlet_key);
    let mut totals: BTreeMap<String, i64> = BTreeMap::new();

    for line in lines.iter().filter(|line| line.status == LineStatus::Active) {
        let product = product(line.product_item_id).await?;

        match product.stock_mode {
            StockMode::Service => {}
            StockMode::Stocked => {
                let item = item(line.product_item_id).await?;
                let key = item.ledger_key.ok_or(LeciError::MissingLedgerKey(item.id))?;
                *totals.entry(key).or_default() += line.quantity;
            }
            StockMode::Prepared => {
                let recipe_id = line.recipe_id.ok_or(LeciError::MissingRecipe(line.id))?;
                let explosion = Recipes::new().explode(recipe_id, line.quantity, &[], true).await?;

                for exploded in explosion.lines {
                    if exploded.quantity <= 0 {
                        return Err(LeciError::InvalidQuantity(exploded.quantity));
                    }
                    let item = item(exploded.item_id).await?;
                    let key = item.ledger_key.ok_or(LeciError::MissingLedgerKey(item.id))?;
                    *totals.entry(key).or_default() += exploded.quantity;
                }
            }
        }
    }

    Ok(totals
        .into_iter()
        .filter(|(_, quantity)| *quantity > 0)
        .map(|(item, quantity)| Requirement {
            item,
            location: ledger_location.clone(),
            quantity,
        })
        .collect())
}
