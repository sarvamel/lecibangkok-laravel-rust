# lecibangkok-laravel-rust

Package Laravel for Rust untuk order, baris order, pembayaran, refund, dan diskon pada backend kafe `kedondongmasam`.

- Crate: `lecibangkok-laravel`
- Provider: `LeciBangkokServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo clippy -p lecibangkok-laravel --all-targets --features sqlite -- -D warnings
```
