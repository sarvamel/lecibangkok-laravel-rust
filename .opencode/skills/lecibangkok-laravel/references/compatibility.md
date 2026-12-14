# Compatibility

Versions, features, drivers, CI coverage, release history, and drift for `lecibangkok-laravel`
`0.1.2` (commit `63f4d0c`). The prose version is
[docs/compatibility.md](../../../../docs/compatibility.md).

## 1. Version matrix

| Item | Value | Source |
| --- | --- | --- |
| Package | `lecibangkok-laravel` 0.1.2 | [`Cargo.toml:1-5`](../../../../Cargo.toml#L1-L5), `Cargo.lock:2318-2319` |
| Library name | `lecibangkok_laravel` | [`Cargo.toml:22-23`](../../../../Cargo.toml#L22-L23) |
| Edition | 2024 | [`Cargo.toml:4-4`](../../../../Cargo.toml#L4-L4) |
| MSRV | Rust 1.99 | [`Cargo.toml:5-5`](../../../../Cargo.toml#L5-L5) |
| Framework | `laravel-rust` 0.3.0, `database` feature | [`Cargo.toml:42-42`](../../../../Cargo.toml#L42-L42), `Cargo.lock:1718-1719` |
| License | MIT | [`Cargo.toml:7-7`](../../../../Cargo.toml#L7-L7) |
| Git tag | None | `git tag` returns no output |

The library crate name differs from the package name: consumers write
`use lecibangkok_laravel::...`.

## 2. Dependencies

| Dependency | Manifest | Locked | Role |
| --- | --- | --- | --- |
| `laravel-rust` | 0.3.0, `database` only | 0.3.0 | Framework, model, transaction, events |
| `serde` | 1, `derive` | 1.0.230 | Model serialization |
| `serde_json` | 1 | 1.0.157 | Event payloads |
| `thiserror` | 2 | 2.0.21 | Error derive |
| `nanasmadu-laravel` | 0.1.2 | 0.1.2 | Catalogue, products, variants, modifiers, prices, channels |
| `pisangambon-laravel` | 0.1.0 | 0.1.0 | Recipe selection and explosion |
| `manggagedong-laravel` | 0.1.2 | 0.1.2 | Kitchen fulfillments and reversal |
| `dukupalembang-laravel` | 0.1.0 | 0.1.0 | Money, currency, basis point math, allocation |
| `sawomatang-laravel` | 0.1.0 | 0.1.0 | Units in recipe explosion |
| `salakbali-laravel` | 0.1.0 | 0.1.0 | Contacts, reached through the outlet package |
| `markisaungu-laravel` | 0.1.0 | 0.1.0 | Loyalty earn and redeem |
| `jeruknipis-laravel` | 0.1.0 | 0.1.0 | Outlets, registers, shifts, cash movements |
| `jambubiji-laravel` | 0.1.0 | 0.1.0 | Stock ledger, claims, balances |
| `nanasmuda-laravel` | 0.1.3 | 0.1.3 | Coupons, redemptions, revocations |

Sources: [`Cargo.toml:41-55`](../../../../Cargo.toml#L41-L55), and `Cargo.lock` entries:
`nanasmadu` 2625-2626, `pisangambon` 2801-2802, `manggagedong` 2423-2424, `dukupalembang`
807-808, `sawomatang` 3251-3252, `salakbali` 3225-3226, `markisaungu` 2438-2439, `jeruknipis`
1531-1532, `jambubiji` 1520-1521, `nanasmuda` 2638-2639, `serde` 3303-3304, `serde_json`
3333-3334, `thiserror` 3632-3633.

Dev dependencies add `laravel-rust` with `database-sqlite` and `minijinja`, and `tokio` with
`macros` and `rt` ([`Cargo.toml:67-69`](../../../../Cargo.toml#L67-L69)).

The crate enables no driver by default. The `sqlite`, `postgres`, and `mysql` features forward
to the matching `laravel-rust` feature so the crate builds alone for `cargo publish` and docs.rs
([`Cargo.toml:57-65`](../../../../Cargo.toml#L57-L65)). An application picks the driver on its
own `laravel-rust` dependency.

## 3. Owner calls

| Owner | Calls | Anchor |
| --- | --- | --- |
| `nanasmadu` | `find_product_by_item`, `find_item_by_id`, `resolve_priced`, `find_variant_by_id`, `find_modifier_by_id` | [`src/services/cashier/mod.rs:118-132`](../../../../src/services/cashier/mod.rs#L118-L132), [`src/services/cashier/add_line.rs:43-65`](../../../../src/services/cashier/add_line.rs#L43-L65) |
| `pisangambon` | `require`, `explode` | [`src/services/cashier/add_line.rs:94-98`](../../../../src/services/cashier/add_line.rs#L94-L98), [`src/services/cashier/mod.rs:339-341`](../../../../src/services/cashier/mod.rs#L339-L341) |
| `manggagedong` | `fulfill`, `fulfillments_for_order`, `find_fulfillment_by_key`, `reverse_fulfillment` | [`src/services/cashier/fulfill.rs:26-64`](../../../../src/services/cashier/fulfill.rs#L26-L64), [`src/services/cashier/refund.rs:265-272`](../../../../src/services/cashier/refund.rs#L265-L272) |
| `jambubiji` | `claim`, `apply`, `release`, `claims` | [`src/services/cashier/confirm.rs:59-74`](../../../../src/services/cashier/confirm.rs#L59-L74), [`src/services/cashier/mod.rs:213-224`](../../../../src/services/cashier/mod.rs#L213-L224) |
| `jeruknipis` | `find_outlet`, `find_register`, `find_shift`, `record_cash` | [`src/services/cashier/mod.rs:145-179`](../../../../src/services/cashier/mod.rs#L145-L179), [`src/services/cashier/pay.rs:96-104`](../../../../src/services/cashier/pay.rs#L96-L104) |
| `markisaungu` | `earn`, `redeem` | [`src/services/cashier/pay.rs:203-210`](../../../../src/services/cashier/pay.rs#L203-L210), [`src/services/cashier/refund.rs:298-305`](../../../../src/services/cashier/refund.rs#L298-L305) |
| `nanasmuda` | `redeem`, `revoke` | [`src/services/cashier/apply_coupon.rs:56-74`](../../../../src/services/cashier/apply_coupon.rs#L56-L74), [`src/services/cashier/void.rs:42-45`](../../../../src/services/cashier/void.rs#L42-L45) |
| `dukupalembang` | `Currency`, `Money`, `mul_bps`, `allocate` | [`src/support/normalize_currency.rs:5-12`](../../../../src/support/normalize_currency.rs#L5-L12), [`src/support/mul_bps.rs:6-10`](../../../../src/support/mul_bps.rs#L6-L10) |
| `sawomatang` | Unit conversion inside recipe explosion | [`src/services/cashier/mod.rs:341-341`](../../../../src/services/cashier/mod.rs#L341-L341) |

`salakbali` is reached through `jeruknipis`; the cashier does not call it directly.

## 4. Database support

| Driver | Feature | CI job | Local probe |
| --- | --- | --- | --- |
| SQLite | `sqlite` | `test` | Yes, in memory |
| PostgreSQL 18 | `postgres` | `postgres` | No |
| MySQL 8.4 | `mysql` | `mysql` | No |

The harness uses SQLite memory unless `TEST_DATABASE_URL` is set
([`tests/common/mod.rs:36-51`](../../../../tests/common/mod.rs#L36-L51)). The `justfile` starts
Docker services for PostgreSQL on port 5433 and MySQL on port 3307
([`justfile:12-20`](../../../../justfile#L12-L20)).

The package uses `lock_for_update` on the order row
([`src/services/cashier/mod.rs:85-92`](../../../../src/services/cashier/mod.rs#L85-L92)). The same
integration suite runs on all three drivers in CI.

## 5. CI

The workflow runs on a push to `main` and on a pull request
([`.github/workflows/ci.yml:3-6`](../../../../.github/workflows/ci.yml#L3-L6)).

| Job | Steps | Lines |
| --- | --- | --- |
| `test` | fmt, clippy `-D warnings`, all-target tests, doctests, all features, docs `-D warnings`, `cargo publish --dry-run` | 20-53 |
| `postgres` | all-target tests and doctests against PostgreSQL 18 | 55-86 |
| `mysql` | all-target tests and doctests against MySQL 8.4 | 88-120 |
| `playground` | `cargo test -p playground` | 122-135 |
| `msrv` | `cargo check` on Rust 1.99.0, with and without `postgres` | 137-153 |
| `package` | `cargo package -p lecibangkok-laravel --list` | 155-164 |

## 6. Release history

| Version | Date | Evidence | Notes |
| --- | --- | --- | --- |
| 0.1.0 | 2026-12-12 | `CHANGELOG.md:20-39` | Seven tables, cashier methods, totals, idempotent payments and refunds, claims, void, refund |
| 0.1.1 | Not in the changelog | `git show --stat 7bb3506` | Release commit changes only `Cargo.toml`; no tag |
| 0.1.2 | 2026-12-13 | `CHANGELOG.md:7-18`, `git show --stat 60d0a97` | Owner lookups replace direct reads; three after-commit events; owner bumps |

The 0.1.2 code change touches `src/events.rs`, `src/lib.rs`, `add_line`, `apply_coupon`, `find`,
`fulfill`, `pay`, `refund`, and the tests (`git show --stat 60d0a97`). The release commit adds
the event paragraph to `README.md` and `docs/introduction.md` (`git show --stat e53a4a1`).

## 7. Upgrade notes

- **0.1.0 to 0.1.2:** the events are additive. The owner minimums move to `nanasmadu` 0.1.2,
  `nanasmuda` 0.1.3, and `manggagedong` 0.1.2, because the package now resolves records through
  owner lookup services (`CHANGELOG.md:13-18`). Raise pinned owners.
- **Listener errors:** `OrderPaid`, `OrderFulfilled`, and `OrderRefunded` fire after the write
  commits. A failing listener does not undo the order.
  ([`src/services/cashier/pay.rs:149-155`](../../../../src/services/cashier/pay.rs#L149-L155)).
- **Keys:** payment and refund keys are global and the columns hold 191 bytes. Choose keys unique
  across the application
  ([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).

## 8. Drift at `63f4d0c`

| ID | Observation | Anchor |
| --- | --- | --- |
| D-001 | The changelog has no `0.1.1` entry | `CHANGELOG.md:7-39` |
| D-002 | No path writes `PaymentStatus::Refunded`; a refunded payment stays `captured` | `src/services/cashier/refund.rs:25-197` |
| D-003 | `OrderStatus::Refunded` ignores the amount when every line is refunded | `src/services/cashier/refund.rs:160-167` |
| D-004 | `DuplicateKey` is never constructed; a duplicate surfaces as `Database` | `src/error.rs:35-40` |
| D-005 | `InsufficientStock` is never constructed; a short balance surfaces as `Ledger` | `src/error.rs:125-134` |
| D-006 | Payment and refund keys are global, not per order | `src/services/cashier/pay.rs:38-45`, `src/services/cashier/refund.rs:42-47` |
| D-007 | Keys allow 255 bytes but the columns hold 191 | `src/support/normalize_optional.rs:3-20` |
| D-008 | Cash overpayment is one sale movement; change is not a movement | `src/services/cashier/pay.rs:96-104` |
| D-009 | `void` does not reverse loyalty points | `src/services/cashier/void.rs:40-89` |
| D-010 | `refund` reverses points only when every active line is refunded | `src/services/cashier/refund.rs:137-148` |
| D-011 | `totals` writes without a transaction or order lock | `src/services/cashier/find.rs:11-13` |
| D-012 | `rounding_total` is always zero | `src/services/cashier/mod.rs:294-297` |
| D-013 | `points_redeemed` is never written | `src/models/order.rs:93-95` |
| D-014 | `release_claims` releases at most 100 claims | `src/services/cashier/mod.rs:212-224` |
| D-015 | Prepared requirements ignore line modifiers | `src/services/cashier/mod.rs:339-350` |
| D-016 | `open` does not check outlet or register active flags | `src/services/cashier/mod.rs:145-180` |
| D-017 | The order currency is not checked against the outlet currency | `src/services/cashier/open.rs:35-39` |
| D-018 | A refund defaults to cash when no payment or method is given | `src/services/cashier/refund.rs:86-105` |
| D-019 | Non-cash void and refund do not call an outside provider | `src/services/cashier/void.rs:57-73` |
| D-020 | A negative modifier delta can make a line subtotal negative | `src/services/cashier/add_line.rs:100-105` |
| D-021 | `find_order_by_key` does not trim the key | `src/services/cashier/find.rs:20-23` |
| D-022 | Catalogue query errors surface as `Database` | `src/services/cashier/mod.rs:118-132` |
| D-023 | `build.rs` watches `tests/database/migrations`, which does not exist | `build.rs:3-7` |

These are recorded, not fixed. Documentation and skill work did not change source, tests,
migrations, manifests, or gates.

## 9. Verification

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The results, with timestamps and exit codes, are in [evidence.md](evidence.md).
