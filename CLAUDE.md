# id-support

Plugin OpenIDEA (Rust → WebAssembly) untuk koreksi bahasa Indonesia. Cara build dan pakai: `README.md`.

- Baca `notes/README.md` dan `notes/gotchas.md` sebelum mengubah sesuatu.
- Versi ada di dua tempat dan harus sama: `Cargo.toml` dan `plugin.toml` (plus `change-notes`). Kamus hanya
  ditulis ulang di komputer pengguna kalau versinya berubah.
- Jangan mengubah `data/id_ID.dic` / `data/id_ID.aff`; kata baru masuk ke `data/tambahan.txt`.
