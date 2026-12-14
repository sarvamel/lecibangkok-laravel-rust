# Compatibility

This page records what `lecibangkok-laravel` `0.1.2` builds against, which database drivers CI
covers, how the version was released, and the drift found at commit `63f4d0c`.

## Version matrix

| Item | Value | Source |
| --- | --- | --- |
| Package | `lecibangkok-laravel` 0.1.2 | `Cargo.toml:1-5`, `Cargo.lock:2318-2319` |
| Library name | `lecibangkok_laravel` | `Cargo.toml:22-23` |
| Edition | 2024 | `Cargo.toml:4-4` |
| MSRV | Rust 1.99 | `Cargo.toml:5-5` |
| Framework | `laravel-rust` 0.3.0, `database` feature | `Cargo.toml:42-42`, `Cargo.lock:1718-1719` |
| License | MIT | `Cargo.toml:7-7` |
| Git tag | None | `git tag` returns no output |

The manifest enables no `laravel-rust` driver by default. The `sqlite`, `postgres`, and `mysql`
features forward to the matching driver feature so the crate can build alone for `cargo publish`
and docs.rs ([`Cargo.toml:57-65`](../Cargo.toml#L57-L65)). An application chooses the driver on
its own `laravel-rust` dependency.

## Owner packages

The locked versions at `63f4d0c` match the manifest constraints:

| Owner package | Locked version | Used for | Lock anchor |
| --- | --- | --- | --- |
| `nanasmadu-laravel` | 0.1.2 | Catalogue, products, variants, modifiers, prices, channels | `Cargo.lock:2625-2626` |
| `pisangambon-laravel` | 0.1.0 | Recipe selection and explosion | `Cargo.lock:2801-2802` |
| `manggagedong-laravel` | 0.1.2 | Kitchen fulfillments and reversal | `Cargo.lock:2423-2424` |
| `jambubiji-laravel` | 0.1.0 | Stock ledger, claims, balances | `Cargo.lock:1520-1521` |
| `jeruknipis-laravel` | 0.1.0 | Outlets, registers, shifts, cash movements | `Cargo.lock:1531-1532` |
| `salakbali-laravel` | 0.1.0 | Contacts, read through the outlet package | `Cargo.lock:3225-3226` |
| `markisaungu-laravel` | 0.1.0 | Loyalty earn and redeem | `Cargo.lock:2438-2439` |
| `nanasmuda-laravel` | 0.1.3 | Coupons, redemptions, revocations | `Cargo.lock:2638-2639` |
| `dukupalembang-laravel` | 0.1.0 | Money, currency, basis point math, allocation | `Cargo.lock:807-808` |
| `sawomatang-laravel` | 0.1.0 | Units in recipe explosion | `Cargo.lock:3251-3252` |

Support crates: `serde` 1.0.230, `serde_json` 1.0.157, and `thiserror` 2.0.21 are locked
(`Cargo.lock:3303-3304`, `:3333-3334`, `:3632-3633`). The manifest asks for major versions only
([`Cargo.toml:41-45`](../Cargo.toml#L41-L45)).

The package calls these owner operations inside its own transaction:

| Owner | Operations used | Anchor |
| --- | --- | --- |
| `nanasmadu` | `find_product_by_item`, `find_item_by_id`, `find_variant_by_id`, `find_modifier_by_id`, `resolve_priced` | `src/services/cashier/mod.rs:118-132`, `src/services/cashier/add_line.rs:43-57` |
| `pisangambon` | `require`, `explode` | `src/services/cashier/add_line.rs:94-98`, `src/services/cashier/mod.rs:341-341` |
| `manggagedong` | `fulfill`, `fulfillments_for_order`, `find_fulfillment_by_key`, `reverse_fulfillment` | `src/services/cashier/fulfill.rs:26-64`, `src/services/cashier/refund.rs:265-272` |
| `jambubiji` | `claim`, `apply`, `release`, `claims` | `src/services/cashier/confirm.rs:59-74`, `src/services/cashier/mod.rs:213-224` |
| `jeruknipis` | `find_outlet`, `find_register`, `find_shift`, `record_cash` | `src/services/cashier/mod.rs:145-177`, `src/services/cashier/pay.rs:96-104` |
| `salakbali` | Contact lookup through the outlet package | `src/services/cashier/mod.rs:145-177` |
| `markisaungu` | `earn`, `redeem` | `src/services/cashier/pay.rs:203-210`, `src/services/cashier/refund.rs:298-305` |
| `nanasmuda` | `redeem`, `revoke` | `src/services/cashier/apply_coupon.rs:56-74`, `src/services/cashier/void.rs:42-45` |
| `dukupalembang` | `Currency`, `Money`, `mul_bps`, `allocate` | `src/support/normalize_currency.rs:5-12`, `src/support/mul_bps.rs:6-10` |
| `sawomatang` | Unit conversion inside recipe explosion | `src/services/cashier/mod.rs:341-341` |

## Database support

| Driver | Feature | CI job | Local probe |
| --- | --- | --- | --- |
| SQLite | `sqlite` | Test (SQLite), `.github/workflows/ci.yml:19-53` | Yes, in memory |
| PostgreSQL 18 | `postgres` | Test (PostgreSQL), `.github/workflows/ci.yml:55-86` | No |
| MySQL 8.4 | `mysql` | Test (MySQL), `.github/workflows/ci.yml:88-120` | No |

The test harness uses SQLite memory unless `TEST_DATABASE_URL` is set
([`tests/common/mod.rs:36-51`](../tests/common/mod.rs#L36-L51)). `justfile` starts Docker
services and runs the same suite against PostgreSQL on port 5433 and MySQL on port 3307
([`justfile:12-20`](../justfile#L12-L20)).

The package uses row locks through `lock_for_update` on the order row
([`src/services/cashier/mod.rs:85-92`](../src/services/cashier/mod.rs#L85-L92)). CI runs the same
integration suite on all three drivers, so a lock or SQL difference that breaks a driver
surfaces there.

## CI

`.github/workflows/ci.yml` runs on a pull request and on a push to `main`
([`.github/workflows/ci.yml:3-6`](../.github/workflows/ci.yml#L3-L6)).

| Job | Steps | Lines |
| --- | --- | --- |
| Test (SQLite) | fmt, clippy with `-D warnings`, all-target tests, doctests, all features, docs with `-D warnings`, `cargo publish --dry-run` | 20-53 |
| Test (PostgreSQL) | all-target tests and doctests against PostgreSQL 18 | 55-86 |
| Test (MySQL) | all-target tests and doctests against MySQL 8.4 | 88-120 |
| Playground smoke test | `cargo test -p playground` | 122-135 |
| MSRV (1.99) | `cargo check` on Rust 1.99.0, with and without `postgres` | 137-153 |
| Package | `cargo package -p lecibangkok-laravel --list` | 155-164 |

## Release history

| Version | Date | Evidence | Notes |
| --- | --- | --- | --- |
| 0.1.0 | 2026-12-12 | `CHANGELOG.md:20-39` | First release: seven tables, the cashier methods, totals, idempotent payments and refunds, claims, void, and refund |
| 0.1.1 | Not in the changelog | `git show --stat 7bb3506` | The release commit changes only `Cargo.toml`; there is no changelog section and no tag |
| 0.1.2 | 2026-12-13 | `CHANGELOG.md:7-18`, `git show --stat 60d0a97` | Owner lookups replace direct table reads; three after-commit events; owner dependency bumps |

The 0.1.2 change touches `src/events.rs`, `src/lib.rs`, `add_line`, `apply_coupon`, `find`,
`fulfill`, `pay`, `refund`, and the integration tests
(`git show --stat 60d0a97`). The release commit also adds the event paragraph to the README and
introduction (`git show --stat e53a4a1`).

## Upgrade notes

- **0.1.0 to 0.1.2:** the events are additive, but the owner minimums move to `nanasmadu` 0.1.2,
  `nanasmuda` 0.1.3, and `manggagedong` 0.1.2. An application that pinned older owners must
  raise them, because the package now resolves records through owner lookup services
  (`CHANGELOG.md:13-18`).
- **Event listeners:** `OrderPaid`, `OrderFulfilled`, and `OrderRefunded` fire after the write
  commits ([`src/services/cashier/pay.rs:149-153`](../src/services/cashier/pay.rs#L149-L153)).
  A listener that fails does not undo the order.
- **Idempotency keys:** payment and refund keys are global and the columns hold 191 bytes.
  Choose keys that are unique across the whole application, not just one order
  ([`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114)).

## Drift at `63f4d0c`

| ID | Observation | Why it matters | Anchor | Status |
| --- | --- | --- | --- | --- |
| D-001 | The changelog has no `0.1.1` entry | The repository does not describe what the 0.1.1 release changed | `CHANGELOG.md:7-39` | Open |
| D-002 | No path writes `PaymentStatus::Refunded` | A refunded payment stays `captured`; the refund row is the record | `src/services/cashier/refund.rs:19-198` | Open |
| D-003 | `OrderStatus::Refunded` ignores the amount when every line is refunded | A refund below the total paid can still end as `refunded` | `src/services/cashier/refund.rs:160-167` | Open |
| D-004 | `DuplicateKey` is never constructed | A duplicate key surfaces as `Database` | `src/error.rs:35-40` | Open |
| D-005 | `InsufficientStock` is never constructed | A short balance surfaces as `Ledger` | `src/error.rs:125-134` | Open |
| D-006 | Payment and refund idempotency keys are global, not per order | A key reused on another order returns the earlier row | `src/services/cashier/pay.rs:38-45`, `src/services/cashier/refund.rs:42-47` | Open |
| D-007 | Idempotency keys allow 255 bytes but columns allow 191 | A long key passes validation and fails as `Database` | `src/support/normalize_optional.rs:3-20` | Open |
| D-008 | Cash overpayment is one sale movement; change is not a movement | The drawer total exceeds the net sale | `src/services/cashier/pay.rs:96-104` | Open |
| D-009 | `void` does not reverse loyalty points | Points from a paid then voided order remain | `src/services/cashier/void.rs:40-89` | Open |
| D-010 | `refund` reverses points only when every active line is refunded | A refund that reaches the paid total but leaves a line active keeps the points | `src/services/cashier/refund.rs:137-148` | Open |
| D-011 | `totals` writes without a transaction or order lock | A concurrent write can interleave with a recalculation | `src/services/cashier/find.rs:11-13` | Open |
| D-012 | `rounding_total` is always zero | The column and `OrderTotals` field are reserved | `src/services/cashier/mod.rs:294-297` | Open |
| D-013 | `points_redeemed` is never written | Points redeemed on an order are not stored | `src/models/order.rs:93-95` | Open |
| D-014 | `release_claims` releases at most 100 claims | More than 100 held claims leave the rest held | `src/services/cashier/mod.rs:212-224` | Open |
| D-015 | Prepared requirements ignore line modifiers | A modifier that changes ingredients is not in the claim quantity | `src/services/cashier/mod.rs:339-350` | Open |
| D-016 | `open` does not check outlet or register active flags | An order can open on an inactive outlet or register | `src/services/cashier/mod.rs:145-180` | Open |
| D-017 | The order currency is not checked against the outlet currency | The outlet currency only supplies default rates | `src/services/cashier/open.rs:35-39` | Open |
| D-018 | A refund defaults to cash when no payment or method is given | A card refund without method or payment becomes a cash movement | `src/services/cashier/refund.rs:86-105` | Open |
| D-019 | Non-cash void and refund do not call an outside provider | A card or QRIS reversal is recorded locally only | `src/services/cashier/void.rs:57-73` | Open |
| D-020 | A negative modifier delta can make a line subtotal negative | Recalculation then treats the subtotal as a zero weight | `src/services/cashier/add_line.rs:100-105` | Open |
| D-021 | `find_order_by_key` does not trim the key | A key with surrounding spaces does not match | `src/services/cashier/find.rs:20-23` | Open |
| D-022 | Catalogue query errors surface as `Database` | A caller cannot match a catalogue error from these paths | `src/services/cashier/mod.rs:118-132` | Open |
| D-023 | `build.rs` watches `tests/database/migrations`, which does not exist | The second watch is a no-op | `build.rs:3-7`, `tests/` listing | Open |

These are documented, not fixed. The task is documentation and a usage skill; source, tests,
migrations, manifests, and gates were not changed.

## Verification

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

At `63f4d0c` on 2026-12-14, the local probes passed: 17 integration tests, one doctest, fmt, and
clippy. PostgreSQL and MySQL were not run locally; CI covers them. The exact probe log is in
`.opencode/skills/lecibangkok-laravel/references/evidence.md`.

## Reading path

- [introduction.md](introduction.md) for the model.
- [installation.md](installation.md) for setup.
- [architecture.md](architecture.md) for the schema and write paths.
- [errors.md](errors.md) for the error contract.
