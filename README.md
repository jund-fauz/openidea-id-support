# Bahasa Indonesia untuk OpenIDEA

Plugin koreksi bahasa Indonesia untuk [OpenIDEA](https://github.com/l0ng-ai/openidea).

| Pemeriksaan | Contoh | Dikerjakan oleh |
| --- | --- | --- |
| Salah ketik | `menggunkan` → `menggunakan` | Pemeriksa ejaan bawaan IDE, memakai kamus dari plugin ini |
| Kata tidak baku | `aktifitas` → `aktivitas`, `kerjasama` → `kerja sama` | Plugin |
| Penulisan di/ke | `dirumah` → `di rumah`, `di gunakan` → `digunakan` | Plugin |
| Kata berulang | `yang yang` → `yang` | Plugin |

Tekan Alt+Enter pada kata yang ditandai untuk memperbaiki satu kata atau seluruh berkas.

Yang diperiksa: seluruh teks di Markdown dan teks biasa, teks dan label (`title`, `placeholder`, …) di
HTML/Blade/Vue, serta komentar dan string di kode. Nama variabel, URL, path, blok kode Markdown, dan string
satu kata berhuruf kecil (`'resiko'`, biasanya kunci array) dilewati.

## Pemasangan

1. Settings › Plugins › _Install Plugin from Package File…_, pilih `dist/jund-fauz.id-support-<versi>.oiplugin`.
2. Klik **Salin path kamus** di notifikasi yang muncul (atau jalankan _Bahasa Indonesia: Salin Path Kamus_).
3. Tempel path itu di Settings › Editor › Natural Languages › Spelling › Custom dictionaries.

Langkah 2-3 cukup sekali. API plugin tidak bisa mendaftarkan kamus sendiri. Tanpa langkah itu pemeriksa
bawaan tetap menandai kata Indonesia sebagai salah ketik.

## Pengembangan

```sh
cargo test                    # logika, dengan mock host
openidea-plugin build         # dist/plugin.wasm + check
openidea-plugin pack .        # paket .oiplugin
```

Daftar kata ada di `data/*.txt`; aturan pengisiannya tertulis di baris pertama tiap berkas. SDK diambil
dari tag OpenIDEA di `Cargo.toml`; ganti tag-nya untuk memakai API yang lebih baru.

## Lisensi

LGPL-3.0-only (`LICENSE`). `data/id_ID.dic` dan `data/id_ID.aff` berasal dari
[hunspell-id](https://github.com/shuLhan/hunspell-id) (lewat LibreOffice/dictionaries), © 2004-2022 hunspell-id
Authors, tidak diubah; penyesuaiannya dilakukan saat plugin berjalan (`src/dictionary.rs`).
