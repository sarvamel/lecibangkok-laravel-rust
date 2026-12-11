# lecibangkok-laravel

`lecibangkok-laravel` menyediakan orders, order lines, payments, refunds, and discounts untuk aplikasi Laravel for Rust.

Provider `LeciBangkokServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use lecibangkok_laravel::LeciBangkokServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(LeciBangkokServiceProvider);
    })
    .create();
```
