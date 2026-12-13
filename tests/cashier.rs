//! Integration tests for the cashier.

mod common;

use laravel::Application;
use laravel::event;

use jambubiji_laravel::{ClaimQuery, ClaimStatus, Ledger};
use jeruknipis_laravel::{CashMovementKind, Outlets};
use lecibangkok_laravel::{
    AddLine, Cashier, LeciError, NewOrder, OrderEventKind, OrderFulfilled, OrderPaid, OrderRefunded, OrderStatus,
    Payment, PaymentMethodInput, Refund, ReservationMode,
};
use nanasmadu_laravel::Channel;
use nanasmuda_laravel::{CouponEngine, NewCoupon};

fn cashier() -> Cashier {
    Cashier::new()
}

async fn open(sale: &common::Sale) -> lecibangkok_laravel::Order {
    cashier()
        .open(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await
        .expect("open order")
}

async fn cash_total(shift_id: i64) -> i64 {
    Outlets::new()
        .cash_movements(shift_id)
        .await
        .expect("cash movements")
        .into_iter()
        .map(|movement| movement.amount)
        .sum()
}

#[laravel::test(app = common::create)]
async fn opens_a_draft_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let order = open(&sale).await;

    assert_eq!(order.status, OrderStatus::Draft);
    assert_eq!(order.grand_total, 0);
    assert_eq!(order.currency, "IDR");

    let events = cashier().events(order.id).await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, OrderEventKind::Opened);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adds_a_line_and_recomputes_totals(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;

    let line = cashier().add_line(order.id, AddLine::new(item, 2)).await?;

    assert_eq!(line.quantity, 2);
    assert_eq!(line.unit_price, 10_000);
    assert_eq!(line.line_subtotal, 20_000);

    let totals = cashier().totals(order.id).await?;
    assert_eq!(totals.subtotal, 20_000);
    // The test outlet sets no tax or service charge.
    assert_eq!(totals.grand_total, 20_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn applies_a_coupon_and_reduces_the_total(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    CouponEngine::new("IDR")
        .create(NewCoupon::fixed("SAVE10", 1_000, "IDR"))
        .await?;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 2)).await?;

    let applied = cashier().apply_coupon(order.id, "save10", None).await?;
    assert_eq!(applied.discount, 1_000);

    let totals = cashier().totals(order.id).await?;
    assert_eq!(totals.discount_total, 1_000);
    assert_eq!(totals.grand_total, 19_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn pays_in_full_and_marks_the_order_paid(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 2)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;

    let payment = cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
        .await?;
    assert_eq!(payment.amount, 20_000);

    let order = cashier().find_order(order.id).await?.expect("order");
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(order.paid_total, 20_000);
    assert_eq!(order.change_total, 0);

    assert_eq!(cash_total(sale.shift_id).await, 20_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn cash_overpayment_records_change(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;

    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 12_000, "IDR"))
        .await?;

    let order = cashier().find_order(order.id).await?.expect("order");
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(order.change_total, 2_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn non_cash_overpayment_is_rejected(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;

    let result = cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Card, 12_000, "IDR"))
        .await;

    assert!(matches!(
        result,
        Err(LeciError::Overpayment {
            amount: 12_000,
            remaining: 10_000
        })
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_payment_is_idempotent(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;

    let payment = Payment::new(PaymentMethodInput::Cash, 10_000, "IDR").idempotency_key("pay-1");
    let first = cashier().pay(order.id, payment.clone()).await?;
    let second = cashier().pay(order.id, payment).await?;

    assert_eq!(first.id, second.id);
    assert_eq!(cashier().payments(order.id).await?.len(), 1);
    assert_eq!(cash_total(sale.shift_id).await, 10_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fulfilling_a_stocked_order_moves_stock(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 3)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 30_000, "IDR"))
        .await?;

    let result = cashier().fulfill(order.id, "lecibangkok:fulfill:1").await?;
    assert_eq!(result.order.status, OrderStatus::Fulfilled);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    // Repeating the call returns the same order without moving stock again.
    let again = cashier().fulfill(order.id, "lecibangkok:fulfill:2").await?;
    assert_eq!(again.order.status, OrderStatus::Fulfilled);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fulfilling_a_prepared_order_consumes_ingredients(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ingredient_key, _) = common::prepared("latte", 15_000).await;
    common::stock(&ingredient_key, &sale.outlet_key, 1_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 2)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 30_000, "IDR"))
        .await?;

    let result = cashier().fulfill(order.id, "lecibangkok:fulfill:1").await?;
    assert_eq!(result.order.status, OrderStatus::Fulfilled);
    assert_eq!(result.fulfillments.len(), 1);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new()
        .balance(&ingredient_key, &location)
        .await?
        .expect("balance");
    // The recipe uses 150 ml per drink, so two drinks take 300 ml.
    assert_eq!(balance.quantity, 700);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn voiding_a_draft_order_revokes_the_coupon(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    CouponEngine::new("IDR")
        .create(NewCoupon::fixed("SAVE10", 1_000, "IDR"))
        .await?;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().apply_coupon(order.id, "SAVE10", None).await?;

    let order = cashier().void(order.id, "customer left").await?;
    assert_eq!(order.status, OrderStatus::Void);

    let discounts = cashier().discounts(order.id).await?;
    assert_eq!(discounts.len(), 1);
    assert!(discounts[0].revoked_at.is_some());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refunding_a_fulfilled_stocked_order_returns_stock_and_cash(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 2)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
        .await?;
    cashier().fulfill(order.id, "lecibangkok:fulfill:1").await?;

    let refund = cashier().refund(order.id, Refund::new("returned")).await?;
    assert_eq!(refund.amount, 20_000);

    let order = cashier().find_order(order.id).await?.expect("order");
    assert_eq!(order.status, OrderStatus::Refunded);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 10);

    // The sale and the refund cancel out in the drawer.
    assert_eq!(cash_total(sale.shift_id).await, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refunding_one_line_marks_the_order_partially_refunded(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (latte, _) = common::stocked("latte", 10_000).await;
    let (cake, _) = common::stocked("cake", 5_000).await;
    let order = open(&sale).await;
    let latte_line = cashier().add_line(order.id, AddLine::new(latte, 1)).await?;
    cashier().add_line(order.id, AddLine::new(cake, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 15_000, "IDR"))
        .await?;

    cashier()
        .refund(order.id, Refund::new("cold").lines([latte_line.id]))
        .await?;

    let order = cashier().find_order(order.id).await?.expect("order");
    assert_eq!(order.status, OrderStatus::PartiallyRefunded);

    let lines = cashier().order_lines(order.id).await?;
    let refunded = lines.iter().find(|line| line.id == latte_line.id).expect("line");
    assert_eq!(refunded.status, lecibangkok_laravel::LineStatus::Refunded);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn claim_mode_holds_stock_until_the_order_is_voided(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;
    let cashier = Cashier::with_reservation(ReservationMode::Claim);
    let order = cashier
        .open(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cashier.add_line(order.id, AddLine::new(item, 4)).await?;
    cashier.confirm(order.id, "lecibangkok:confirm:1").await?;

    let owner = format!("order:{}", order.key);
    let held = Ledger::new()
        .claims(ClaimQuery::new().owner(owner.clone()).status(ClaimStatus::Held))
        .await?;
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].quantity, 4);

    cashier.void(order.id, "customer left").await?;

    let still_held = Ledger::new()
        .claims(ClaimQuery::new().owner(owner).status(ClaimStatus::Held))
        .await?;
    assert!(still_held.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn voiding_a_confirmed_order_returns_a_partial_payment(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 2)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 5_000, "IDR"))
        .await?;

    let order = cashier().find_order(order.id).await?.expect("order");
    assert_eq!(order.status, OrderStatus::Confirmed);
    assert_eq!(order.paid_total, 5_000);

    let order = cashier().void(order.id, "customer left").await?;
    assert_eq!(order.status, OrderStatus::Void);
    assert_eq!(order.paid_total, 0);

    let payments = cashier().payments(order.id).await?;
    assert_eq!(payments.len(), 1);
    assert_eq!(payments[0].status, lecibangkok_laravel::PaymentStatus::Void);

    // The partial sale and its refund cancel out in the drawer.
    assert_eq!(cash_total(sale.shift_id).await, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn cash_movements_use_the_sale_and_refund_kinds(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;
    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 10_000, "IDR"))
        .await?;
    cashier().fulfill(order.id, "lecibangkok:fulfill:1").await?;
    cashier().refund(order.id, Refund::new("returned")).await?;

    let movements = Outlets::new().cash_movements(sale.shift_id).await?;
    let kinds: Vec<CashMovementKind> = movements.iter().map(|movement| movement.kind).collect();
    assert_eq!(kinds, vec![CashMovementKind::Sale, CashMovementKind::Refund]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn lists_the_orders_opened_on_a_shift(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let first = open(&sale).await;
    let second = open(&sale).await;
    cashier().add_line(first.id, AddLine::new(item, 1)).await?;
    cashier().add_line(second.id, AddLine::new(item, 2)).await?;

    let orders = cashier().orders_for_shift(sale.shift_id).await?;
    let ids: Vec<i64> = orders.iter().map(|order| order.id).collect();

    assert_eq!(ids, vec![first.id, second.id]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn dispatches_paid_fulfilled_and_refunded_after_commit(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;
    let order = open(&sale).await;
    cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cashier().confirm(order.id, "lecibangkok:confirm:1").await?;

    let events = event::fake();

    cashier()
        .pay(order.id, Payment::new(PaymentMethodInput::Cash, 10_000, "IDR"))
        .await?;
    events.assert_dispatched_where::<OrderPaid>(|paid| paid.order_id == order.id && paid.grand_total == 10_000);

    cashier().fulfill(order.id, "lecibangkok:fulfill:1").await?;
    events.assert_dispatched_where::<OrderFulfilled>(|fulfilled| fulfilled.order_id == order.id);

    let refund = cashier().refund(order.id, Refund::new("returned")).await?;
    events.assert_dispatched_where::<OrderRefunded>(|refunded| {
        refunded.order_id == order.id && refunded.refund_id == refund.id && refunded.amount == refund.amount
    });
    events.assert_dispatched_times::<OrderRefunded>(1);

    Ok(())
}
