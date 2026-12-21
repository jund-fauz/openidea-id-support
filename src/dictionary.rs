//! Kamus Hunspell yang dibaca pemeriksa ejaan bawaan IDE lewat
//! Settings › Editor › Natural Languages › Spelling › Custom dictionaries.

use crate::rules::{CLITICS, NON_STANDARD, PREPOSITIONS, entries};
use std::collections::BTreeSet;

const DIC: &str = include_str!("../data/id_ID.dic");
const AFF: &str = include_str!("../data/id_ID.aff");
const EXTRA: &str = include_str!("../data/tambahan.txt");

/// Flag NOSUGGEST: diterima, tapi sebisanya tidak disarankan. `spellbook` (0.4) baru
/// menerapkannya pada saran ngram; saran berjarak satu-dua huruf masih bisa memuatnya,
/// dan setelah dipilih akan ditandai plugin.
const FLAG: &str = "!!";

/// Isi `id_ID.aff`.
pub fn aff() -> String {
    AFF.replacen("FLAG long\n", &format!("FLAG long\nNOSUGGEST {FLAG}\n"), 1)
}

/// Entri kamus asli ditambah akhiran tanpa awalan: `kirim` yang punya `dikirimkan`
/// (`Dk`/`Mk`) juga punya `kirimkan` (`k0`), `lengkap` juga `lengkapi` (`i0`).
fn with_imperatives(entry: &str) -> String {
    let Some((word, flags)) = entry.split_once('/') else { return entry.to_owned() };
    let pairs: Vec<&str> = (0..flags.len()).step_by(2).filter_map(|i| flags.get(i..i + 2)).collect();
    let mut out = format!("{word}/{flags}");
    for (from, add) in [(["Dk", "Mk"], "k0"), (["Di", "Mi"], "i0")] {
        if from.iter().any(|f| pairs.contains(f)) && !pairs.contains(&add) {
            out.push_str(add);
        }
    }
    out
}

/// Kata-kata di [`EXTRA`].
pub fn extra_words() -> impl Iterator<Item = &'static str> {
    EXTRA.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace)
}

/// Isi `id_ID.dic`: kamus asli yang dilengkapi, ditambah kata yang sudah ditandai
/// plugin ini supaya pemeriksa bawaan tidak menandai kata yang sama dua kali.
pub fn dic() -> String {
    let rules = || entries(NON_STANDARD).chain(entries(PREPOSITIONS));
    let bad: BTreeSet<&str> = rules().map(|(bad, _)| bad).collect();
    let word_of = |entry: &'static str| entry.split('/').next().unwrap_or(entry);
    let (_, body) = DIC.split_once('\n').unwrap_or_default();
    let original: Vec<&str> = body.lines().filter(|l| !l.is_empty()).collect();
    let listed: BTreeSet<&str> = original.iter().map(|l| word_of(l)).collect();

    let mut added = BTreeSet::new();
    for (bad, good) in rules() {
        if !listed.contains(bad) {
            added.insert(format!("{bad}/{FLAG}"));
        }
        added.extend(CLITICS.iter().map(|c| format!("{bad}{c}/{FLAG}")));
        // Bentuk baku yang belum ada di kamus asli tidak boleh jadi typo.
        for word in good.split(' ') {
            added.extend(CLITICS.iter().map(|c| format!("{word}{c}")));
            if !listed.contains(word) {
                added.insert(word.to_owned());
            }
        }
    }
    added.extend(extra_words().map(|w| format!("{w}/n0")));
    // Pemeriksa bawaan memecah kata ulang: "masing-masing" dinilai sebagai "masing".
    for entry in original.iter().map(|l| word_of(l)).filter(|w| !w.starts_with('-')) {
        added.extend(
            entry.split('-').filter(|p| p.len() > 2 && !listed.contains(p) && !bad.contains(p)).map(str::to_owned),
        );
    }

    let mut out = format!("{}\n", original.len() + added.len());
    // Entri tidak baku tetap ada karena turunannya bisa sah (`beritahu` → `memberitahu`).
    let original = original.into_iter().map(|entry| {
        let mut full = with_imperatives(entry);
        if bad.contains(word_of(entry)) {
            full.push_str(if full.contains('/') { "" } else { "/" });
            full.push_str(FLAG);
        }
        full
    });
    for entry in original.chain(added) {
        out.push_str(&entry);
        out.push('\n');
    }
    out
}
