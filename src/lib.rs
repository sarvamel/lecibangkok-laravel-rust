//! Orders, order lines, payments, refunds, and discounts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`LeciBangkokServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use lecibangkok_laravel::LeciBangkokServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(LeciBangkokServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::LeciBangkokServiceProvider;
