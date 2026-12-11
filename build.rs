//! Rebuilds the crate when embedded migrations change.

fn main() {
    for path in ["database/migrations", "tests/database/migrations"] {
        println!("cargo::rerun-if-changed={path}");
    }
}
