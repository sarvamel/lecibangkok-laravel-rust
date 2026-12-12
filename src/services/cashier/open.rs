use std::sync::atomic::{AtomicU64, Ordering};

use laravel::db::{self, Transaction};
use laravel::model::create;

use crate::error::LeciResult;
use crate::models::{Order, OrderEventKind, OrderStatus};
use crate::support::{NewOrder, normalize_currency, normalize_optional, now};

use super::{Cashier, event, validate_register_and_shift};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A key that is unique within this process and ordered by time.
pub(crate) fn order_key() -> String {
    let millis = now().as_millisecond();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);

    format!("{millis:013x}{counter:04x}")
}

impl Cashier {
    /// Opens a draft order on an open shift.
    pub async fn open(&self, input: NewOrder) -> LeciResult<Order> {
        let NewOrder {
            outlet_id,
            register_id,
            shift_id,
            customer_contact_id,
            member_id,
            channel,
            currency,
            notes,
        } = input;
        let currency = normalize_currency(&currency)?;
        let notes = normalize_optional(notes)?;
        let key = order_key();

        validate_register_and_shift(outlet_id, register_id, shift_id).await?;

        let opened_at = now();

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Order> {
            let order = create!(Order {
                key,
                outlet_id,
                register_id,
                shift_id,
                customer_contact_id,
                member_id,
                status: OrderStatus::Draft,
                channel,
                currency,
                subtotal: 0,
                discount_total: 0,
                service_total: 0,
                tax_total: 0,
                rounding_total: 0,
                grand_total: 0,
                paid_total: 0,
                change_total: 0,
                points_earned: 0,
                points_redeemed: 0,
                notes,
                opened_at,
                confirmed_at: None,
                paid_at: None,
                fulfilled_at: None,
                voided_at: None,
                ..
            })
            .await?;

            event(order.id, OrderEventKind::Opened, None).await?;

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
