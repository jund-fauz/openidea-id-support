# 0001: Ejaan lewat kamus pemeriksa bawaan, aturan lewat plugin

- **Tanggal:** 2026-12-21
- **Status:** Berlaku (dipilih Claude, belum ditinjau pengguna)

## Konteks

OpenIDEA sudah punya pemeriksa ejaan (Inggris) yang tahu mana komentar, string, dan nama di kode. Plugin tidak bisa
mematikan atau menggantinya, dan plugin tidak mendapat pohon sintaks. Tanpa kamus, hampir setiap kata Indonesia
ditandai salah ketik. Pemeriksa itu menerima kamus Hunspell lewat setelan `spelling.customDictionaries`.

## Keputusan

- Plugin menulis `id_ID.dic`/`.aff` ke folder datanya; pengguna mendaftarkan path-nya sekali.
- Plugin sendiri hanya memeriksa yang tidak bisa dinilai kamus: kata tidak baku, penulisan di/ke, kata berulang.
- Kata yang ditandai plugin dimasukkan ke kamus, supaya tidak ditandai dua kali.

## Alternatif yang ditolak

- **Semua ejaan di plugin:** pemeriksa bawaan tetap menandai kata Indonesia, jadi setiap kata bertanda ganda.
- **Plugin menulis `settings.toml` sendiri:** butuh izin risiko tinggi `fs.write` dan bisa bentrok dengan IDE yang
  sedang jalan.
- **Fork OpenIDEA:** lihat keputusan 0001 di `openidea/notes`.

## Konsekuensi

- Ada satu langkah manual saat pemasangan pertama.
- Kalau plugin atau salah satu pemeriksaannya dimatikan sementara kamus tetap terdaftar, kata tidak baku lolos.

## Dampak ke API publik/SemVer

Rilis pertama, 0.1.0. Path kamus menjadi kontrak: kalau berubah, pengguna harus mendaftarkannya ulang.
