# lecibangkok-laravel-rust

Package Laravel for Rust untuk order, baris order, pembayaran, refund, dan diskon.

- Crate: `lecibangkok-laravel`
- Provider: `LecibangkokServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `Order`, `OrderLine`, `LineModifier`, `OrderPayment`, `OrderRefund`,
  `OrderDiscount`, `OrderEvent`.
- `OrderStatus` (`Draft`, `Confirmed`, `Paid`, `Fulfilled`, `PartiallyRefunded`,
  `Refunded`, `Void`) dan `LineStatus` (`Active`, `Void`, `Refunded`).
- `PaymentMethod`, `PaymentStatus`, `RefundStatus`, `OrderEventKind`.
- `NewOrder`, `AddLine`, `Payment`, `PaymentMethodInput`, `Refund`,
  `CashierConfig`, `ReservationMode`, `OrderTotals`, `FulfillmentResult`.
- `OrderPaid`, `OrderFulfilled`, `OrderRefunded` (event after-commit).
- `Cashier`, `LeciError`, `LeciResult`.

## Aturan

- Satu order bergerak `draft` → `confirmed` → `paid` → `fulfilled`, lalu bisa
  `void` (sebelum `fulfilled`) atau `refund`. `void` dan `refunded` final.
- Setiap transisi menulis satu baris `lecibangkok_order_events`.
- Total dihitung ulang setiap kali baris atau diskon berubah: `subtotal` dari
  `line_subtotal`, diskon dialokasikan ke baris lewat `dukupalembang::allocate`,
  service dan pajak mengikuti `Product::service_chargeable`/`taxable` serta tarif
  outlet, `grand_total = subtotal - discount + service + tax + rounding`, dan
  `change_total = max(0, paid_total - grand_total)`.
- Pembayaran hanya boleh dari status `confirmed`. Tunai boleh lebih bayar
  (sisanya jadi kembalian); metode lain ditolak bila melebihi sisa tagihan. Order
  menjadi `paid` saat total pembayaran tercatat mencapai `grand_total`.
- `pay` dan `refund` menerima idempotency key; mengulang key yang sama
  mengembalikan baris lama tanpa menulis pembayaran atau refund baru.
- Mode `ReservationMode::None` (default) tidak menahan stok saat `confirm`; stok
  bergerak saat `fulfill`. Mode `Claim` membuat claim `order:<key>` saat `confirm`.
- `fulfill` hanya boleh dari status `paid`, idempotent per order: baris `prepared`
  memanggil `manggagedong::Kitchen::fulfill`, baris `stocked` menulis movement
  `sale` negatif lewat `jambubiji::Ledger`, baris `service` tidak menyentuh stok.
  Claim yang masih terbuka di-release lebih dulu, lalu movement penjualan menulis
  saldo sekali, jadi stok tidak terhitung dua kali.
- `void` me-release claim, me-revoke kupon aktif, dan untuk order `paid` menandai
  pembayaran `void` serta mencatat kas keluar. Tidak ada movement stok karena stok
  belum dikonsumsi.
- `refund` bekerja per baris atau penuh. Baris `prepared` dibalik lewat
  `manggagedong::reverse_fulfillment`, baris `stocked` mengembalikan stok lewat
  `jambubiji::Ledger`, kupon penuh di-revoke, poin earn dibalik lewat
  `markisaungu`, dan refund tunai mencatat `jeruk::record_cash` negatif. Refund
  sebelum `fulfill` tidak menyentuh stok karena belum ada movement.
- `lecibangkok` memegang transaksi luar; panggilan package daun berjalan sebagai
  savepoint di dalamnya.
- `pay` yang melunasi order mengirim `OrderPaid`, `fulfill` yang berhasil mengirim
  `OrderFulfilled`, dan `refund` baru mengirim `OrderRefunded`. Event dikirim setelah
  transaksi commit; pengulangan idempotent tidak mengirim event kedua.
- Package ini tidak memuat UI, auth, atau HTTP.

## Test

```sh
cargo test -p lecibangkok-laravel --all-targets --features sqlite
cargo test -p lecibangkok-laravel --doc --features sqlite
cargo clippy -p lecibangkok-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
lecibangkok-laravel = "0.1"
```

Daftarkan `LecibangkokServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
