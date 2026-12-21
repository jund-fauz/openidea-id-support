//! Aturan bahasa: kata tidak baku, penulisan di/ke, dan kata berulang.

use crate::regions::{Kind, Region};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::OnceLock;

pub const NON_STANDARD: &str = include_str!("../data/baku.txt");
pub const PREPOSITIONS: &str = include_str!("../data/kata-depan.txt");
const PAIRS: &str = include_str!("../data/dua-kata.txt");
const PASSIVE: &str = include_str!("../data/imbuhan-di.txt");

/// Klitik yang boleh menempel pada kata di daftar.
pub const CLITICS: &[&str] = &["nya", "ku", "mu", "lah", "kah", "pun"];

/// Kata tugas yang tidak pernah sah ditulis dua kali berturut-turut.
const REPEATED: &[&str] = &["yang", "dan", "di", "ke", "dari", "untuk", "dengan", "pada", "adalah", "atau"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    NonStandard,
    Preposition,
    Repeated,
}

impl Rule {
    pub fn code(self) -> &'static str {
        match self {
            Rule::NonStandard => "kata-tidak-baku",
            Rule::Preposition => "penulisan-di-ke",
            Rule::Repeated => "kata-berulang",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub span: Range<usize>,
    pub rule: Rule,
    pub replacement: String,
}

pub struct Options {
    pub non_standard: bool,
    pub prepositions: bool,
    /// Huruf kecil.
    pub ignored: HashSet<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self { non_standard: true, prepositions: true, ignored: HashSet::new() }
    }
}

/// Baris `salah = benar` sebuah berkas data.
pub fn entries(data: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    lines(data).filter_map(|l| l.split_once('=')).map(|(a, b)| (a.trim(), b.trim()))
}

fn lines(data: &'static str) -> impl Iterator<Item = &'static str> {
    data.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

struct Tables {
    words: HashMap<&'static str, (&'static str, Rule)>,
    pairs: HashMap<&'static str, &'static str>,
    passive: HashSet<&'static str>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| Tables {
        words: entries(NON_STANDARD)
            .map(|(a, b)| (a, (b, Rule::NonStandard)))
            .chain(entries(PREPOSITIONS).map(|(a, b)| (a, (b, Rule::Preposition))))
            .collect(),
        pairs: entries(PAIRS).collect(),
        passive: lines(PASSIVE).collect(),
    })
}

fn lookup(lower: &str) -> Option<(String, Rule)> {
    let words = &tables().words;
    if let Some((good, rule)) = words.get(lower) {
        return Some(((*good).to_owned(), *rule));
    }
    CLITICS.iter().find_map(|clitic| {
        let (good, rule) = words.get(lower.strip_suffix(clitic)?)?;
        Some((format!("{good}{clitic}"), *rule))
    })
}

/// `good` dengan gaya huruf `original`: RESIKO → RISIKO, Resiko → Risiko.
fn match_case(original: &str, good: &str) -> String {
    if original.chars().count() > 1 && original.chars().all(char::is_uppercase) {
        return good.to_uppercase();
    }
    if original.starts_with(char::is_uppercase) {
        let mut chars = good.chars();
        return chars.next().into_iter().flat_map(char::to_uppercase).chain(chars).collect();
    }
    good.to_owned()
}

/// Kata biasa: huruf kecil, Berawalan Kapital, atau KAPITAL (bukan camelCase).
fn plain_case(word: &str) -> bool {
    word.chars().skip(1).all(char::is_lowercase) || word.chars().all(char::is_uppercase)
}

/// Potongan tanpa spasi yang merupakan URL, path, email atau kode.
fn is_code(chunk: &str) -> bool {
    let inner_dot = |w: &[u8]| w[0].is_ascii_alphanumeric() && w[1] == b'.' && w[2].is_ascii_alphanumeric();
    chunk.contains(['_', '$', '@', '=', '{', '}'])
        || ["://", "->", "::", "()"].iter().any(|s| chunk.contains(s))
        || chunk.starts_with(['/', '#', '.', '~'])
        || chunk.matches('/').count() > 1
        || chunk.contains(|c: char| c.is_ascii_digit())
        || chunk.as_bytes().windows(3).any(inner_dot)
}

/// Kata di `span`; `None` menandai batas yang memutus pasangan kata.
fn words(text: &str, span: Range<usize>, escapes: bool, out: &mut Vec<Option<Range<usize>>>) {
    let slice = &text[span.clone()];
    let mut from = 0;
    while from < slice.len() {
        let rest = &slice[from..];
        let len = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let chunk = &rest[..len];
        let base = span.start + from;
        if is_code(chunk) {
            out.push(None);
        } else {
            let mut start = None;
            let mut chars = chunk.char_indices();
            while let Some((i, c)) = chars.next() {
                if c.is_alphabetic() {
                    start.get_or_insert(i);
                    continue;
                }
                if let Some(s) = start.take() {
                    out.push(Some(base + s..base + i));
                }
                out.push(None);
                // `\n`: huruf escape bukan bagian kata berikutnya.
                if c == '\\' && escapes {
                    chars.next();
                }
            }
            if let Some(s) = start {
                out.push(Some(base + s..base + len));
            }
        }
        let gap = &rest[len..];
        let blank = gap.find(|c: char| !c.is_whitespace()).unwrap_or(gap.len());
        // Baris kosong memisahkan paragraf.
        if gap[..blank].matches('\n').count() > 1 {
            out.push(None);
        }
        from += len + blank;
    }
}

/// Masalah di `regions`, urut dan tidak tumpang tindih.
pub fn check(text: &str, regions: &[Region], options: &Options) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    let mut found = Vec::new();
    for region in regions {
        let content = text[region.span.clone()].trim();
        // 'resiko' tanpa spasi dan berhuruf kecil biasanya kunci array atau nama kolom.
        if region.kind == Kind::String
            && !content.contains(char::is_whitespace)
            && !content.starts_with(char::is_uppercase)
        {
            continue;
        }
        found.clear();
        words(text, region.span.clone(), region.kind == Kind::String, &mut found);
        let mut i = 0;
        while i < found.len() {
            let Some(word) = found[i].clone() else {
                i += 1;
                continue;
            };
            if let Some(next) = found.get(i + 1).cloned().flatten()
                && let Some(finding) = pair(text, &word, &next, options)
            {
                i += 2;
                out.push(finding);
                continue;
            }
            i += 1;
            out.extend(single(text, word, options));
        }
    }
    out
}

fn single(text: &str, span: Range<usize>, options: &Options) -> Option<Finding> {
    let word = &text[span.clone()];
    if word.len() < 4 || !plain_case(word) {
        return None;
    }
    let lower = word.to_lowercase();
    let (good, rule) = lookup(&lower)?;
    let on = if rule == Rule::NonStandard { options.non_standard } else { options.prepositions };
    if !on || options.ignored.contains(&lower) {
        return None;
    }
    let replacement = match_case(word, &good);
    Some(Finding { span, rule, replacement })
}

fn pair(text: &str, first: &Range<usize>, second: &Range<usize>, options: &Options) -> Option<Finding> {
    let (a, b) = (&text[first.clone()], &text[second.clone()]);
    // Panjang kata terpanjang di tabel; sekaligus menghindari alokasi sia-sia.
    if a.len() > 9 || !plain_case(a) || !plain_case(b) {
        return None;
    }
    let (la, lb) = (a.to_lowercase(), b.to_lowercase());
    let span = first.start..second.end;
    if options.prepositions && la == lb && REPEATED.contains(&la.as_str()) {
        return Some(Finding { span, rule: Rule::Repeated, replacement: a.to_owned() });
    }
    let joined = format!("{la} {lb}");
    if options.ignored.contains(&joined) {
        return None;
    }
    if options.non_standard
        && let Some(good) = tables().pairs.get(joined.as_str())
    {
        return Some(Finding { span, rule: Rule::NonStandard, replacement: match_case(a, good) });
    }
    // Kapital di tengah ("di Buka") kemungkinan nama.
    if options.prepositions && la == "di" && (b == lb || a == "DI") && tables().passive.contains(lb.as_str()) {
        let replacement = match_case(a, &format!("di{lb}"));
        return Some(Finding { span, rule: Rule::Preposition, replacement });
    }
    None
}
