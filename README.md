# Kalkulator Tanggal

CLI kecil berbahasa Indonesia untuk menghitung tanggal, ditulis dengan Rust
tanpa dependensi tambahan (hanya standard library).

## Fitur

- **selisih** — hitung jarak hari antara dua tanggal
- **umur** — hitung umur dari tanggal lahir sampai hari ini (WIB)
- **tambah / kurang** — geser tanggal maju atau mundur sejumlah hari
- **hari** — cari nama hari dari sebuah tanggal

## Cara pakai

Butuh [Rust](https://rustup.rs) terpasang, lalu:

```bash
cargo run -- selisih 2026-01-01 2026-12-12
cargo run -- umur 2002-11-27
cargo run -- tambah 2026-12-12 30
cargo run -- kurang 2026-12-12 30
cargo run -- hari 2026-12-12
```

Atau bangun versi rilisnya:

```bash
cargo build --release
./target/release/kalkulator-tanggal selisih 2026-01-01 2026-12-12
```

Format tanggal selalu `YYYY-MM-DD`.

## Contoh keluaran

```text
$ kalkulator-tanggal selisih 2026-01-01 2026-12-12
Kamis 1 Januari 2026  ->  Sabtu 12 Desember 2026
Selisih: 345 hari (49 minggu 2 hari)

$ kalkulator-tanggal tambah 2026-12-12 30
tambah 30 hari dari Sabtu 12 Desember 2026
Hasil: Senin 11 Januari 2027
```

## Tes

```bash
cargo test
```

## Lisensi

MIT

## Versi Android

Kalkulator Tanggal juga tersedia sebagai aplikasi Android. Unduh APK dari [GitHub Releases](https://github.com/indonlol123/kalkulator-tanggal/releases/latest), lalu pasang berkas `kalkulator-tanggal-v1.0.0.apk`. Kode sumber Android dan cara build ulang ada di folder [`android/`](android/).
