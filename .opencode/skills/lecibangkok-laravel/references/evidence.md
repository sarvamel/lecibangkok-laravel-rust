# Evidence

What the documentation for `lecibangkok-laravel` `0.1.2` covers, the source anchor behind each
material claim, the probes that were run, and the decisions taken while writing. Package commit
`63f4d0c`, no git tag, analyzed `2026-12-14`.

## 1. Coverage ledger

| Deliverable | Lines | Covers | Primary sources |
| --- | --- | --- | --- |
| `README.md` | 359 | Scope, install, quick start, lifecycle, rules, API, integration, drift, tests | `src/lib.rs`, `src/provider.rs`, cashier modules, migration, `tests/` |
| `docs/introduction.md` | 124 | Model, boundaries, lifecycle, money rules, reading path | `src/services/cashier/mod.rs`, models, support |
| `docs/installation.md` | 197 | Requirements, dependencies, providers, migrations, connection, verification | `Cargo.toml`, `src/provider.rs`, `tests/common/mod.rs`, CI |
| `docs/usage.md` | 443 | Every operation, a complete sale, split payment, void, refund | `src/services/cashier/*`, models, `tests/cashier.rs` |
| `docs/architecture.md` | 369 | Module map, schema, write paths, totals, locks, events, decision table | `src/services/cashier/*`, migration, `src/events.rs` |
| `docs/errors.md` | 212 | Error pipeline, all 35 variants, per-operation failures, retry rules | `src/error.rs`, service modules |
| `docs/compatibility.md` | 166 | Versions, owners, drivers, CI, release history, drift | `Cargo.toml`, `Cargo.lock`, CI, `git` |
| `.opencode/skills/lecibangkok-laravel/SKILL.md` | 174 | Scope, fast path, rules, footguns, reference map, verification | Same as docs, compact |
| `references/api.md` | 498 | Exact public surface, inputs, models, enums, events, owner calls | `src/lib.rs`, `src/support/types/*`, models, `src/events.rs` |
| `references/recipes.md` | 431 | 26 task recipes from open to full sale | `src/services/cashier/*`, owner packages |
| `references/errors-and-pitfalls.md` | 150 | Error pipeline, variant table, retry matrix, pitfalls | `src/error.rs`, service modules |
| `references/internals.md` | 210 | Module map, schema, transaction matrix, totals, claims, reversal, events | `src/services/cashier/*`, migration, `src/events.rs` |
| `references/compatibility.md` | 166 | Version matrix, owners, drivers, CI, release history, drift | `Cargo.toml`, `Cargo.lock`, CI, `git` |

`references/evidence.md` is this file. The deliverable set is 13 documents plus this ledger.

## 2. Evidence table

| Claim | Anchor |
| --- | --- |
| The public surface is re-exported from the crate root | [`src/lib.rs:26-37`](../../../../src/lib.rs#L26-L37) |
| The provider adds one migration directory and runs `discover` | [`src/provider.rs:4-14`](../../../../src/provider.rs#L4-L14) |
| `LeciError` has 35 variants | [`src/error.rs:6-165`](../../../../src/error.rs#L6-L165) |
| `unpack` maps owner errors and falls back to `Database` | [`src/error.rs:181-214`](../../../../src/error.rs#L181-L214) |
| A duplicate key and a short balance have no constructor | [`src/error.rs:35-40`](../../../../src/error.rs#L35-L40), [`src/error.rs:125-134`](../../../../src/error.rs#L125-L134) |
| Seven tables are created in one migration | [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:3-154`](../../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L3-L154) |
| Payment and refund keys are `varchar(191)`, unique | [`database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs:95-114`](../../../../database/migrations/2027_01_10_000800_lecibangkok_create_order_tables.rs#L95-L114) |
| The order key is a millisecond stamp plus a process counter | [`src/services/cashier/open.rs:12-20`](../../../../src/services/cashier/open.rs#L12-L20) |
| `open` validates outlet, register, and shift before the transaction | [`src/services/cashier/open.rs:39-43`](../../../../src/services/cashier/open.rs#L39-L43) |
| Writes lock the order row with `lock_for_update` | [`src/services/cashier/mod.rs:85-92`](../../../../src/services/cashier/mod.rs#L85-L92) |
| Payment idempotency runs before the currency and status checks | [`src/services/cashier/pay.rs:38-62`](../../../../src/services/cashier/pay.rs#L38-L62) |
| Refund idempotency runs before the status check | [`src/services/cashier/refund.rs:42-61`](../../../../src/services/cashier/refund.rs#L42-L61) |
| The refund method is explicit method, then linked payment, then cash | [`src/services/cashier/refund.rs:102-105`](../../../../src/services/cashier/refund.rs#L102-L105) |
| Cash overpayment is one `sale` movement for the tendered amount | [`src/services/cashier/pay.rs:96-104`](../../../../src/services/cashier/pay.rs#L96-L104) |
| The order becomes paid when captured payments reach the grand total | [`src/services/cashier/pay.rs:110-142`](../../../../src/services/cashier/pay.rs#L110-L142) |
| Fulfillment moves `-quantity` for each stocked line | [`src/services/cashier/fulfill.rs:67-80`](../../../../src/services/cashier/fulfill.rs#L67-L80) |
| The kitchen key is `lecibangkok:<order key>:<line id>` | [`src/services/cashier/mod.rs:207-210`](../../../../src/services/cashier/mod.rs#L207-L210) |
| `release_claims` asks for at most 100 held claims | [`src/services/cashier/mod.rs:212-224`](../../../../src/services/cashier/mod.rs#L212-L224) |
| Totals are recalculated from active lines and the active discount | [`src/services/cashier/mod.rs:227-322`](../../../../src/services/cashier/mod.rs#L227-L322) |
| The discount allocation uses `line_subtotal.max(0)` as weight | [`src/services/cashier/mod.rs:243-249`](../../../../src/services/cashier/mod.rs#L243-L249) |
| `rounding_total` is set to zero | [`src/services/cashier/mod.rs:294-297`](../../../../src/services/cashier/mod.rs#L294-L297) |
| Prepared requirements explode the recipe with no modifiers | [`src/services/cashier/mod.rs:325-364`](../../../../src/services/cashier/mod.rs#L325-L364) |
| Refund reverses stock only when the order was fulfilled | [`src/services/cashier/refund.rs:118-129`](../../../../src/services/cashier/refund.rs#L118-L129), [`src/services/cashier/refund.rs:250-287`](../../../../src/services/cashier/refund.rs#L250-L287) |
| Points and coupon reverse only when no active line remains | [`src/services/cashier/refund.rs:131-148`](../../../../src/services/cashier/refund.rs#L131-L148) |
| `refunded` is set when no active line remains or the refunded total reaches the paid total | [`src/services/cashier/refund.rs:160-167`](../../../../src/services/cashier/refund.rs#L160-L167) |
| Three events dispatch after the commit | [`src/services/cashier/pay.rs:149-155`](../../../../src/services/cashier/pay.rs#L149-L155), [`src/services/cashier/fulfill.rs:105-111`](../../../../src/services/cashier/fulfill.rs#L105-L111), [`src/services/cashier/refund.rs:184-194`](../../../../src/services/cashier/refund.rs#L184-L194) |
| `CashierConfig` defaults to no reservation, 900 seconds, zero points | [`src/support/types/cashier_config.rs:5-21`](../../../../src/support/types/cashier_config.rs#L5-L21) |
| The suite has 17 integration tests and one doctest | `tests/cashier.rs`, [`src/lib.rs:8-17`](../../../../src/lib.rs#L8-L17) |
| CI runs SQLite, PostgreSQL, MySQL, playground, MSRV, and package jobs | [`.github/workflows/ci.yml:20-164`](../../../../.github/workflows/ci.yml#L20-L164) |

## 3. Drift table

| ID | Observation | Anchor | Status |
| --- | --- | --- | --- |
| D-001 | No `0.1.1` changelog entry | `CHANGELOG.md:7-39` | Open |
| D-002 | `PaymentStatus::Refunded` is never written | `src/services/cashier/refund.rs:25-197` | Open |
| D-003 | `OrderStatus::Refunded` can be set below `paid_total` | `src/services/cashier/refund.rs:160-167` | Open |
| D-004 | `DuplicateKey` is never constructed | `src/error.rs:35-40` | Open |
| D-005 | `InsufficientStock` is never constructed | `src/error.rs:125-134` | Open |
| D-006 | Payment and refund keys are global, not per order | `src/services/cashier/pay.rs:38-45`, `src/services/cashier/refund.rs:42-47` | Open |
| D-007 | Keys allow 255 bytes, columns hold 191 | `src/support/normalize_optional.rs:3-20` | Open |
| D-008 | Cash change is not a cash movement | `src/services/cashier/pay.rs:96-104` | Open |
| D-009 | `void` does not reverse loyalty points | `src/services/cashier/void.rs:40-89` | Open |
| D-010 | `refund` reverses points only on a full active-line refund | `src/services/cashier/refund.rs:137-148` | Open |
| D-011 | `totals` writes without a transaction or lock | `src/services/cashier/find.rs:11-13` | Open |
| D-012 | `rounding_total` is always zero | `src/services/cashier/mod.rs:294-297` | Open |
| D-013 | `points_redeemed` is never written | `src/models/order.rs:93-95` | Open |
| D-014 | `release_claims` is limited to 100 claims | `src/services/cashier/mod.rs:212-224` | Open |
| D-015 | Prepared requirements ignore modifiers | `src/services/cashier/mod.rs:339-350` | Open |
| D-016 | `open` does not check outlet or register active flags | `src/services/cashier/mod.rs:145-180` | Open |
| D-017 | The order currency is not checked against the outlet currency | `src/services/cashier/open.rs:35-39` | Open |
| D-018 | A refund defaults to cash without a payment or method | `src/services/cashier/refund.rs:86-105` | Open |
| D-019 | Non-cash void and refund call no outside provider | `src/services/cashier/void.rs:57-73` | Open |
| D-020 | A negative modifier delta can make a line subtotal negative | `src/services/cashier/add_line.rs:100-105` | Open |
| D-021 | `find_order_by_key` does not trim its argument | `src/services/cashier/find.rs:20-23` | Open |
| D-022 | Catalogue query errors surface as `Database` | `src/services/cashier/mod.rs:118-132` | Open |
| D-023 | `build.rs` watches a missing `tests/database/migrations` | `build.rs:3-7` | Open |

## 4. Probe log

Run from `/root/project/lecibangkok-laravel-rust` at `63f4d0c` on `2026-12-14`.

| Probe | Command | Result | Exit |
| --- | --- | --- | --- |
| All targets | `cargo test -p lecibangkok-laravel --all-targets --features sqlite` | 0 lib tests, 17 integration tests passed | 0 |
| Doc tests | `cargo test -p lecibangkok-laravel --doc --features sqlite` | 1 doctest passed | 0 |
| Format | `cargo fmt --all -- --check` | No diff | 0 |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | No warning, finished in 2m25s | 0 |
| Anchors and links | `/tmp/opencode/lecibangkok-anchor-probe.sh` | No missing link, no missing file, no out-of-range anchor | 0 |
| Markdown lint | `npx --yes markdownlint-cli2@0.23.2 --no-globs --config /root/project/manifesting/.markdownlint-cli2.yaml <14 files>` | 14 files, 0 issues | 0 |

PostgreSQL and MySQL were not probed locally; the CI jobs `postgres` and `mysql` cover them.
The playground check was not run locally; it is a workspace member and the CI `playground` job
covers it.

## 5. Decision log

| ID | Decision | Rationale |
| --- | --- | --- |
| E-001 | Anchor docs at `63f4d0c`, the merge of the 0.1.2 release | It is the checked-out commit and matches `Cargo.toml` 0.1.2 |
| E-002 | Describe 0.1.2 behavior from `60d0a97` and `e53a4a1` | The merge adds no code beyond the release commits |
| E-003 | Do not add `AGENTS.md` to the package | The package has none; the absence is recorded here |
| E-004 | Treat 191 bytes as the key limit in guidance | The column is 191; the 255 normalizer is documented as drift D-007 |
| E-005 | Do not present `PaymentStatus::Refunded` as written | No path writes it; D-002 records the gap |
| E-006 | Present `void` as local-only for non-cash payments | No provider call exists in `void`; D-019 records it |
| E-007 | Link docs with repo-relative paths | Doc files resolve from their own directory |
| E-008 | Use `../../../../` from skill references and `../../../` from the skill entry file | Matches the directory depth of each file |
| E-009 | Keep PostgreSQL and MySQL as CI-only claims | They were not run locally; the probe log says so |
| E-010 | Record drift instead of fixing it | The task is documentation and a skill; source, tests, and gates stay untouched |

## 6. Scope boundary

Changed: `README.md`, `docs/*.md`, and `.opencode/skills/lecibangkok-laravel/**`. Not changed:
`src/`, `tests/`, `database/`, `Cargo.toml`, `Cargo.lock`, `build.rs`, `justfile`, and
`.github/workflows/ci.yml`. The package has no `AGENTS.md` or `AGENT.md`.

## 7. Sources

Read in full or by section: `Cargo.toml`, `Cargo.lock` (relevant entries), `CHANGELOG.md`,
`build.rs`, `justfile`, `src/lib.rs`, `src/provider.rs`, `src/events.rs`, `src/error.rs`, every
model, every cashier module, every support module, the migration, `tests/common/mod.rs`,
`tests/cashier.rs`, `.github/workflows/ci.yml`, `docker-compose.yml`, and the existing
`docs/*.md`.

Owner facts were checked in `nanasmadu-laravel-rust`, `nanasmuda-laravel-rust`,
`pisangambon-laravel-rust`, `manggagedong-laravel-rust`, `jambubiji-laravel-rust`,
`jeruknipis-laravel-rust`, `markisaungu-laravel-rust`, `salakbali-laravel-rust`,
`dukupalembang-laravel-rust`, and `sawomatang-laravel-rust` at the versions in `Cargo.lock`.
