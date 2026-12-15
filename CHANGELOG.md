# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.2 - 2026-12-13

### Added

- `OrderPaid`, `OrderFulfilled`, and `OrderRefunded` events dispatched after the write commits.

### Changed

- Resolve catalogue modifiers, coupon redemptions, and kitchen fulfillments through the owner
  packages' lookup services instead of querying their tables.
- Depend on `nanasmadu-laravel` 0.1.2, `nanasmuda-laravel` 0.1.3, and
  `manggagedong-laravel` 0.1.2.

## 0.1.0 - 2026-12-12

### Added

- Orders in `lecibangkok_orders`, lines in `lecibangkok_order_lines`, line modifiers in
  `lecibangkok_line_modifiers`, payments in `lecibangkok_payments`, refunds in `lecibangkok_refunds`,
  discounts in `lecibangkok_order_discounts`, and events in `lecibangkok_order_events`.
- `Cashier::open`, `add_line`, `apply_coupon`, `confirm`, `pay`, `fulfill`,
  `void`, `refund`, `totals`, and read helpers for orders, lines, payments,
  refunds, discounts, events, and fulfillments, plus the per-shift order list
  `orders_for_shift`.
- Totals that allocate a coupon discount across lines and apply the outlet's
  service charge and tax per product.
- Idempotent payments and refunds, a cash overpayment that becomes change, and a
  non-cash overpayment that is rejected.
- Optional stock claiming at confirmation, and fulfillment that consumes
  prepared recipes through `manggagedong` and moves stocked items through
  `jambubiji`.
- Void and refund that release holds, revoke coupons, reverse kitchen
  fulfillments, return stocked items, and record cash movements.
