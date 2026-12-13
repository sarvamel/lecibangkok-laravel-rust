# lecibangkok-laravel

`lecibangkok-laravel` menyediakan order, baris order, pembayaran, refund, dan
diskon untuk aplikasi Laravel for Rust. Ia memegang satu transaksi penjualan dan
memanggil package lain untuk stok, dapur, kupon, dan loyalitas.

Provider `LecibangkokServiceProvider` mendaftarkan migrasi package. Daftarkan
provider beserta dependency-nya di aplikasi:

```rust
use laravel::Application;
use lecibangkok_laravel::LecibangkokServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(LecibangkokServiceProvider);
    })
    .create();
```

`Cashier` adalah service tanpa state. Alur satu penjualan:

```rust
use lecibangkok_laravel::{
    AddLine, Cashier, NewOrder, Payment, PaymentMethodInput,
};
use nanasmadu_laravel::Channel;

let cashier = Cashier::new();

let order = cashier
    .open(NewOrder::new(outlet_id, register_id, shift_id, Channel::DineIn, "IDR"))
    .await?;

cashier.add_line(order.id, AddLine::new(item_id, 2)).await?;

cashier.confirm(order.id, "lecibangkok:order:1:confirm").await?;

cashier
    .pay(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
    .await?;

let result = cashier.fulfill(order.id, "lecibangkok:order:1:fulfill").await?;

assert_eq!(result.order.status, lecibangkok_laravel::OrderStatus::Fulfilled);
```

Mode reservasi dipilih lewat `Cashier::with_reservation`. Default `None` tidak
menahan stok; `Claim` membuat claim `order:<key>` saat `confirm` lalu
me-release-nya saat `fulfill` atau `void`.

Saat order lunas, terpenuhi, atau direfund, `Cashier` mengirim event `OrderPaid`,
`OrderFulfilled`, atau `OrderRefunded` setelah transaksi commit. Listener aplikasi
dapat memakainya untuk struk, notifikasi, atau sinkronisasi tanpa membaca ulang
tabel order.
