# Contributing

## Setup

```sh
just db-up      # optional, for PostgreSQL and MySQL tests
cargo test --workspace --features sqlite
```

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --features sqlite -- -D warnings
cargo test --workspace --features sqlite
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --features sqlite
```
