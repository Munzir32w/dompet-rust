# Dompet Rust

Aplikasi web pengelola keuangan pribadi sederhana berbahasa Indonesia. Backend Rust (Axum) menyimpan transaksi dalam SQLite; frontend ringan menggunakan HTML, CSS, dan JavaScript.

## Fitur MVP
- Catat pemasukan dan pengeluaran beserta nominal, kategori, deskripsi, dan tanggal.
- Ringkasan saldo bersih, total pemasukan, dan total pengeluaran.
- Riwayat transaksi terbaru serta hapus transaksi.
- Persistensi SQLite lokal; data tetap ada setelah server dimulai ulang.
- Tampilan responsif untuk desktop dan ponsel.

## Jalankan
Pastikan Rust stable dan Cargo terpasang.

```sh
cargo run
```

Buka <http://127.0.0.1:3000>. Secara default database disimpan sebagai `dompet.db` di direktori kerja. Atur `DATABASE_PATH` untuk lokasi lain atau `BIND_ADDR` untuk alamat bind lain.

## API
- `GET /api/transactions` — daftar transaksi.
- `POST /api/transactions` — tambah transaksi dengan JSON `{"description":"Makan siang","amount":25000,"kind":"expense","category":"Makanan","date":"2026-12-08"}`.
- `DELETE /api/transactions/:id` — hapus transaksi.
- `GET /api/summary` — agregat pemasukan, pengeluaran, dan saldo.

Nominal disimpan sebagai rupiah bulat (integer). Aplikasi ini MVP lokal, bukan layanan multi-pengguna; jangan paparkan server ke internet tanpa autentikasi dan pengamanan tambahan.

## Pemeriksaan
Jalankan `cargo test` untuk pengujian persistensi dan perhitungan ringkasan.
