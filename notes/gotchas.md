# Jebakan id-support

- **NOSUGGEST tidak sepenuhnya berlaku.** Gejala: `aktiftas` masih bisa disarankan menjadi `aktifitas`. Sebab:
  `spellbook` 0.4 (parser Hunspell OpenIDEA) hanya memakai flag itu untuk saran ngram. Dibiarkan: setelah dipilih,
  plugin langsung menandainya.
- **Jangan membuang entri tidak baku dari kamus asli.** Turunannya bisa sah: tanpa `beritahu`, kata `memberitahu`
  ikut hilang. Cukup diberi flag.
- **Pemeriksa bawaan memecah kata di tanda hubung**, jadi `masing-masing` dinilai sebagai `masing`. Belahan kata
  ulang ditambahkan otomatis oleh `dictionary::dic`.
