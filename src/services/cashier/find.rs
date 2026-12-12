use manggagedong_laravel::Fulfillment;

use crate::error::LeciResult;
use crate::models::{LineModifier, Order, OrderDiscount, OrderEvent, OrderLine, OrderPayment, OrderRefund};
use crate::support::{FulfillmentResult, OrderTotals};

use super::{Cashier, recalculate};

impl Cashier {
    /// Recomputes and returns the order totals.
    pub async fn totals(&self, order_id: i64) -> LeciResult<OrderTotals> {
        recalculate(order_id).await
    }

    /// Finds an order by ID.
    pub async fn find_order(&self, order_id: i64) -> LeciResult<Option<Order>> {
        Ok(Order::query().filter(Order::id.eq(order_id)).first().await?)
    }

    /// Finds an order by its stable key.
    pub async fn find_order_by_key(&self, key: &str) -> LeciResult<Option<Order>> {
        Ok(Order::query().filter(Order::key.eq(key)).first().await?)
    }

    /// Lists the orders opened on a shift in write order.
    ///
    /// This is the read a closing or reporting caller needs; it does not change
    /// any order state.
    pub async fn orders_for_shift(&self, shift_id: i64) -> LeciResult<Vec<Order>> {
        Ok(Order::query()
            .filter(Order::shift_id.eq(shift_id))
            .order_by(Order::id)
            .get()
            .await?)
    }

    /// Lists the lines of an order in write order.
    pub async fn order_lines(&self, order_id: i64) -> LeciResult<Vec<OrderLine>> {
        super::order_lines(order_id).await
    }

    /// Lists the modifiers of a line.
    pub async fn line_modifiers(&self, line_id: i64) -> LeciResult<Vec<LineModifier>> {
        super::line_modifiers(line_id).await
    }

    /// Lists the payments of an order in write order.
    pub async fn payments(&self, order_id: i64) -> LeciResult<Vec<OrderPayment>> {
        Ok(OrderPayment::query()
            .filter(OrderPayment::order_id.eq(order_id))
            .order_by(OrderPayment::id)
            .get()
            .await?)
    }

    /// Lists the refunds of an order in write order.
    pub async fn refunds(&self, order_id: i64) -> LeciResult<Vec<OrderRefund>> {
        Ok(OrderRefund::query()
            .filter(OrderRefund::order_id.eq(order_id))
            .order_by(OrderRefund::id)
            .get()
            .await?)
    }

    /// Lists the coupons applied to an order.
    pub async fn discounts(&self, order_id: i64) -> LeciResult<Vec<OrderDiscount>> {
        Ok(OrderDiscount::query()
            .filter(OrderDiscount::order_id.eq(order_id))
            .order_by(OrderDiscount::id)
            .get()
            .await?)
    }

    /// Lists the state changes of an order.
    pub async fn events(&self, order_id: i64) -> LeciResult<Vec<OrderEvent>> {
        Ok(OrderEvent::query()
            .filter(OrderEvent::order_id.eq(order_id))
            .order_by(OrderEvent::id)
            .get()
            .await?)
    }

    /// Lists the kitchen records of an order and re-reads the order.
    pub async fn fulfillments(&self, order_id: i64) -> LeciResult<FulfillmentResult> {
        let order = super::order(order_id).await?;
        let fulfillments = Fulfillment::query()
            .filter(Fulfillment::order_key.eq(order.key.as_str()))
            .order_by(Fulfillment::id)
            .get()
            .await?;

        Ok(FulfillmentResult { order, fulfillments })
    }
}
