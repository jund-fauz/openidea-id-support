//! Bagian dokumen yang berisi bahasa manusia: seluruh teks untuk prosa, teks
//! dan atribut berlabel untuk markup, komentar dan string untuk kode.
//! Plugin tidak mendapat pohon sintaks dari IDE, jadi ini lexer kecil.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub span: Range<usize>,
    pub kind: Kind,
}

/// Aturan komentar dan string sebuah keluarga bahasa.
#[derive(Clone, Copy)]
struct Syntax {
    line: &'static [&'static str],
    block: &'static [(&'static str, &'static str)],
    quotes: &'static [u8],
    /// Kunci objek (`"nama":`) bukan teks.
    skip_keys: bool,
}

const C: Syntax = Syntax { line: &["//"], block: &[("/*", "*/")], quotes: b"\"'`", skip_keys: false };
/// `'` di Rust juga lifetime.
const RUST: Syntax = Syntax { quotes: b"\"", ..C };
const PHP: Syntax = Syntax { line: &["//", "#"], quotes: b"\"'", ..C };
const CSS: Syntax = Syntax { line: &[], quotes: b"\"'", ..C };
const JSON: Syntax = Syntax { quotes: b"\"", skip_keys: true, ..C };
const HASH: Syntax = Syntax { line: &["#"], block: &[], quotes: b"\"'", skip_keys: false };
const POWERSHELL: Syntax = Syntax { block: &[("<#", "#>")], ..HASH };
const SQL: Syntax = Syntax { line: &["--"], block: &[("/*", "*/")], quotes: b"'\"", skip_keys: false };
const LUA: Syntax = Syntax { block: &[("--[[", "]]")], ..SQL };

pub fn is_prose(language: &str) -> bool {
    matches!(language, "plaintext" | "text" | "markdown" | "mdx" | "restructuredtext" | "asciidoc" | "latex")
}

fn code_syntax(language: &str) -> Option<Syntax> {
    Some(match language {
        "javascript" | "javascriptreact" | "typescript" | "typescriptreact" | "java" | "kotlin" | "csharp" | "c"
        | "cpp" | "objective-c" | "objective-cpp" | "go" | "swift" | "dart" | "scala" | "groovy" | "arkts"
        | "proto" | "prisma" => C,
        "rust" | "zig" => RUST,
        "css" | "scss" | "less" => CSS,
        "json" | "jsonc" => JSON,
        "python" | "ruby" | "shellscript" | "toml" | "dockerfile" | "makefile" | "perl" | "r" | "elixir"
        | "gdscript" | "graphql" | "terraform" => HASH,
        "powershell" => POWERSHELL,
        "sql" => SQL,
        "lua" => LUA,
        _ => return None,
    })
}

/// Potongan teks yang diperiksa, urut; kosong untuk bahasa yang tidak dikenal.
pub fn regions(language: &str, text: &str) -> Vec<Region> {
    let mut out = Vec::new();
    match language {
        l if is_prose(l) => prose(text, &mut out),
        "html" | "vue" | "svelte" | "astro" | "xml" | "blade" | "php" | "jinja" | "jinja-html" | "django-html"
        | "twig" | "erb" | "razor" | "jsp" => markup(language, text, &mut out),
        "yaml" | "properties" | "ini" | "dotenv" => key_values(text, &mut out),
        l => {
            if let Some(syntax) = code_syntax(l) {
                code(text, 0..text.len(), syntax, &mut out);
            }
        }
    }
    out
}

fn push(out: &mut Vec<Region>, span: Range<usize>, kind: Kind) {
    if span.start < span.end {
        out.push(Region { span, kind });
    }
}

fn find(text: &str, from: usize, end: usize, needle: &str) -> Option<usize> {
    let hay = text.as_bytes().get(from..end)?;
    hay.windows(needle.len()).position(|w| w == needle.as_bytes()).map(|i| from + i)
}

/// Semua teks kecuali blok kode berpagar dan `kode` sebaris.
fn prose(text: &str, out: &mut Vec<Region>) {
    let mut fence: Option<(u8, usize)> = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let body = line.trim_start();
        let first = body.bytes().next().unwrap_or(0);
        let run = body.bytes().take_while(|&b| b == first).count();
        let marker = matches!(first, b'`' | b'~') && run >= 3;
        match fence {
            Some((c, n)) => {
                if marker && c == first && run >= n && body[run..].trim().is_empty() {
                    fence = None;
                }
                continue;
            }
            None if marker => {
                fence = Some((first, run));
                continue;
            }
            None => {}
        }
        let mut from = start;
        while let Some(open) = find(text, from, offset, "`") {
            let Some(close) = find(text, open + 1, offset, "`") else { break };
            push(out, from..open, Kind::Text);
            from = close + 1;
        }
        push(out, from..offset, Kind::Text);
    }
}

/// Komentar dan string di `range`.
fn code(text: &str, range: Range<usize>, syntax: Syntax, out: &mut Vec<Region>) {
    let b = text.as_bytes();
    let end = range.end;
    let mut i = range.start;
    'scan: while i < end {
        let rest = &b[i..end];
        for (open, close) in syntax.block {
            if rest.starts_with(open.as_bytes()) {
                let from = i + open.len();
                let stop = find(text, from, end, close).unwrap_or(end);
                push(out, from..stop, Kind::Text);
                i = (stop + close.len()).min(end);
                continue 'scan;
            }
        }
        for marker in syntax.line {
            // `$#`, `foo#bar` dan `#[attr]` bukan komentar.
            let hash = *marker == "#";
            let attached = i > range.start && !b[i - 1].is_ascii_whitespace();
            if rest.starts_with(marker.as_bytes()) && !(hash && (attached || rest.get(1) == Some(&b'['))) {
                let from = i + marker.len();
                let stop = find(text, from, end, "\n").unwrap_or(end);
                push(out, from..stop, Kind::Text);
                i = stop;
                continue 'scan;
            }
        }
        let c = b[i];
        if syntax.quotes.contains(&c) {
            let triple = c != b'`' && rest.len() >= 6 && rest[1] == c && rest[2] == c;
            let width = if triple { 3 } else { 1 };
            let from = i + width;
            let mut j = from;
            let closed = loop {
                match b[..end].get(j) {
                    None => break false,
                    Some(b'\\') => j += 2,
                    Some(b'\n') if !triple && c != b'`' => break false,
                    Some(&q) if q == c && (!triple || b[j..end].starts_with(&[c, c, c])) => break true,
                    Some(_) => j += 1,
                }
            };
            if !closed {
                // Apostrof atau string yang belum ditutup.
                i += 1;
                continue;
            }
            let after = j + width;
            let key = syntax.skip_keys && b[after..end].iter().find(|c| !c.is_ascii_whitespace()) == Some(&b':');
            if !key {
                push(out, from..j, Kind::String);
            }
            i = after;
            continue;
        }
        i += 1;
    }
}

/// Komentar, dan nilai dari `kunci: nilai` / `kunci=nilai`.
fn key_values(text: &str, out: &mut Vec<Region>) {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        if line.trim_start().starts_with(['#', ';', '!']) {
            push(out, start..offset, Kind::Text);
            continue;
        }
        let colon = line.find(": ").map(|i| i + 1);
        let equals = line.find('=').map(|i| i + 1);
        let at = match (colon, equals) {
            (Some(a), Some(b)) => a.min(b),
            (a, b) => a.or(b).unwrap_or(0),
        };
        // `String`: satu kata huruf kecil (`mode: resiko`) lebih mungkin nilai konfigurasi.
        push(out, start + at..offset, Kind::String);
    }
}

/// Atribut yang isinya dibaca pengguna.
const LABELS: &[&str] = &["title", "placeholder", "alt", "aria-label", "label", "content"];

/// Teks di antara tag dan atribut berlabel; skrip, gaya dan ekspresi template diperiksa sebagai kode.
fn markup(language: &str, text: &str, out: &mut Vec<Region>) {
    let b = text.as_bytes();
    let end = text.len();
    let php = matches!(language, "php" | "blade");
    let mut islands: Vec<(&str, &str)> = vec![("<!--", "-->")];
    if php {
        islands.extend([("<?php", "?>"), ("<?=", "?>")]);
    }
    match language {
        "blade" => islands.extend([("{{--", "--}}"), ("{!!", "!!}"), ("{{", "}}")]),
        "vue" => islands.push(("{{", "}}")),
        "jinja" | "jinja-html" | "django-html" | "twig" => {
            islands.extend([("{#", "#}"), ("{%", "%}"), ("{{", "}}")]);
        }
        "erb" | "jsp" => islands.push(("<%", "%>")),
        "svelte" | "astro" => islands.push(("{", "}")),
        _ => {}
    }
    let embedded = if php { PHP } else { CSS };
    let mut from = 0;
    let mut i = 0;
    'scan: while i < end {
        for &(open, close) in &islands {
            if b[i..].starts_with(open.as_bytes()) {
                push(out, from..i, Kind::Text);
                let start = i + open.len();
                let stop = find(text, start, end, close).unwrap_or(end);
                match open {
                    "<!--" | "{{--" | "{#" => push(out, start..stop, Kind::Text),
                    _ => code(text, start..stop, embedded, out),
                }
                i = (stop + close.len()).min(end);
                from = i;
                continue 'scan;
            }
        }
        // Direktif Blade: `@if ($status === 'x')`.
        if language == "blade" && b[i] == b'@' && b.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
            let mut open = i + 1 + b[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
            while b.get(open) == Some(&b' ') {
                open += 1;
            }
            if b.get(open) == Some(&b'(') {
                push(out, from..i, Kind::Text);
                let stop = closing_paren(b, open);
                code(text, open + 1..stop, PHP, out);
                i = stop;
                from = i;
                continue;
            }
        }
        if b[i] == b'<' && b.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'/' | b'!' | b'?')) {
            push(out, from..i, Kind::Text);
            let close = tag(text, i, out);
            let source = &b[i..close];
            i = close;
            for (open, end_tag, syntax) in [("<script", "</script", C), ("<style", "</style", CSS)] {
                if source.starts_with(open.as_bytes()) && !source.ends_with(b"/>") {
                    i = find(text, close, end, end_tag).unwrap_or(end);
                    code(text, close..i, syntax, out);
                }
            }
            from = i;
            continue;
        }
        i += 1;
    }
    push(out, from..end, Kind::Text);
}

/// Offset `)` pasangan `(` di `open`, atau akhir teks.
fn closing_paren(b: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut quote = None;
    let mut i = open;
    while i < b.len() {
        match (quote, b[i]) {
            (_, b'\\') => i += 1,
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, c @ (b'"' | b'\'')) => quote = Some(c),
            (None, b'(') => depth += 1,
            (None, b')') => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    b.len()
}

/// Mengambil atribut berlabel dari tag di `start`; hasilnya offset setelah `>`.
fn tag(text: &str, start: usize, out: &mut Vec<Region>) -> usize {
    let b = text.as_bytes();
    let mut i = start + 1;
    while i < b.len() {
        match b[i] {
            b'>' => return i + 1,
            q @ (b'"' | b'\'') => {
                let from = i + 1;
                let Some(stop) = b[from..].iter().position(|&c| c == q).map(|n| from + n) else { return b.len() };
                if let Some(name) = b[start..i].strip_suffix(b"=") {
                    let at = name.iter().rposition(|c| c.is_ascii_whitespace()).map_or(0, |n| n + 1);
                    // `:title="…"` (Vue) berisi ekspresi, dan memang tidak cocok di sini.
                    if LABELS.iter().any(|l| l.as_bytes() == &name[at..]) {
                        push(out, from..stop, Kind::String);
                    }
                }
                i = stop + 1;
            }
            _ => i += 1,
        }
    }
    b.len()
}
