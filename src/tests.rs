use super::*;
use openidea_plugin::mock::MockHost;
use std::collections::HashSet;
use std::sync::OnceLock;

fn doc(language: &str, text: &str) -> Document {
    Document { path: "/project/a".into(), language: language.into(), version: 1, text: text.into() }
}

/// (teks asli, pengganti) setiap masalah.
fn found(language: &str, text: &str) -> Vec<(String, String)> {
    let regions = regions::regions(language, text);
    rules::check(text, &regions, &Options::default())
        .into_iter()
        .map(|f| (text[f.span].to_owned(), f.replacement))
        .collect()
}

fn fixes(language: &str, text: &str) -> Vec<String> {
    found(language, text).into_iter().map(|(_, good)| good).collect()
}

fn hunspell() -> &'static spellbook::Dictionary {
    static DICT: OnceLock<spellbook::Dictionary> = OnceLock::new();
    DICT.get_or_init(|| spellbook::Dictionary::new(&dictionary::aff(), &dictionary::dic()).unwrap())
}

#[test]
fn non_standard_words_keep_case_and_clitics() {
    let text = "Aktifitas itu beresiko, RESIKONYA besar. Terimakasih atas kerjasamanya.";
    assert_eq!(fixes("markdown", text), ["Aktivitas", "berisiko", "RISIKONYA", "Terima kasih", "kerja samanya"]);
}

#[test]
fn prepositions_and_prefixes() {
    let text = "Kami dirumah, diantaranya di gunakan. Di buat dari mana? Darimana saja.";
    assert_eq!(fixes("plaintext", text), ["di rumah", "di antaranya", "digunakan", "Dibuat", "Dari mana"]);
}

#[test]
fn correct_text_is_clean() {
    let text = "Kegiatan di rumah digunakan untuk keluar, dibalik, kepada kata kata, di Buka, di. Buat ini.\n\n\
                Data di\n\nambil contoh. Merek dibawa ke luar; ubah rubah itu.";
    assert_eq!(found("plaintext", text), []);
}

#[test]
fn repeated_and_joined_words() {
    assert_eq!(fixes("plaintext", "orang yang yang datang, walau pun hujan"), ["yang", "walaupun"]);
}

#[test]
fn markdown_code_and_urls_are_skipped() {
    let text = "`resiko` https://a.id/resiko/x resiko_id foo.resiko\n```\nresiko\n```\nresiko\n";
    assert_eq!(found("markdown", text).len(), 1);
}

#[test]
fn code_checks_only_comments_and_labels() {
    let js = "const resiko = data['resiko']; // resiko tinggi\n\
              label('Resiko'); t(\"ada resiko\\nresiko\"); let x = `resiko besar`;";
    assert_eq!(found("typescript", js).len(), 5);
    assert_eq!(found("json", r#"{"resiko tinggi": "resiko tinggi"}"#).len(), 1);
    assert_eq!(found("python", "resiko = 1 # resiko\n\"\"\"Analisa data\"\"\"").len(), 2);
    assert_eq!(found("rust", "fn f<'a>(resiko: &'a str) {} // resiko").len(), 1);
    assert_eq!(found("yaml", "resiko: Daftar resiko\nmode: resiko\n# resiko\n").len(), 2);
    assert_eq!(found("bahasa-asing", "resiko").len(), 0);
}

#[test]
fn markup_checks_text_labels_and_embedded_code() {
    let blade = "@if ($resiko === 'resiko')\n<input class=\"resiko tinggi\" placeholder=\"Isi resiko\">\n\
                 <b>Resiko</b> {{ $resiko }} {{ __('Analisa data') }}{{-- jadual --}}\n@endif";
    assert_eq!(fixes("blade", blade), ["risiko", "Risiko", "Analisis", "jadwal"]);
    let php = "<?php\n// ijin\n$ijin = 'Ijin ditolak';\n#[Ijin]\n";
    assert_eq!(fixes("php", php), ["izin", "Izin"]);
    let vue = "<script>let resiko = 'resiko' // resiko\n</script><p>Hutang</p>";
    assert_eq!(fixes("vue", vue), ["risiko", "Utang"]);
}

#[test]
fn unfinished_and_multibyte_text_does_not_panic() {
    let text = "<?php é 'é\\é \" /* é resiko – 😀 <a title=\"é <!-- {{ @if (é '\\";
    let cuts: Vec<usize> = (0..=text.len()).filter(|&i| text.is_char_boundary(i)).collect();
    for language in ["php", "blade", "html", "vue", "typescript", "python", "json", "yaml", "markdown", "lua", "svelte"]
    {
        for &end in &cuts {
            for &start in cuts.iter().filter(|&&s| s <= end) {
                found(language, &text[start..end]);
            }
        }
    }
}

#[test]
fn provider_reports_utf16_ranges_and_fixes() {
    let host = MockHost::install();
    let text = "😀 resiko\ndan hutang";
    host.open_editor("/project/a", "markdown", text, &[]);
    host.refresh_diagnostics(&mut IdSupport);
    let problems = &host.provider_diagnostics()["/project/a"];
    assert_eq!(problems.len(), 2);
    assert_eq!(problems[0].range, Range::new(Position::new(0, 3), Position::new(0, 9)));
    let caret = Position::new(1, 6);
    let actions = IdSupport.code_actions(&doc("markdown", text), Range::new(caret, caret));
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].edits[0].1[0].text, "utang");
    assert_eq!(actions[1].edits[0].1.len(), 2);
    host.set_setting("ignoredWords", "\"Resiko, hutang\"");
    host.refresh_diagnostics(&mut IdSupport);
    assert!(host.provider_diagnostics().get("/project/a").is_none_or(Vec::is_empty));
}

#[test]
fn dictionary_is_installed_once_and_its_path_copied() {
    let host = MockHost::install().with_capabilities(&["storage", "clipboard"]);
    assert!(install_dictionary().unwrap());
    assert!(!install_dictionary().unwrap());
    IdSupport.run_command("copy-dictionary-path", &host.invocation(), None).unwrap();
    assert!(host.clipboard().unwrap().ends_with("/id_ID.dic"));
}

/// Menulis kamus jadi ke `$DICT_OUT` untuk diuji dengan `Speller` asli OpenIDEA.
#[test]
#[ignore = "alat bantu"]
fn export_dictionary() {
    let dir = std::env::var("DICT_OUT").unwrap();
    std::fs::write(format!("{dir}/id_ID.aff"), dictionary::aff()).unwrap();
    std::fs::write(format!("{dir}/id_ID.dic"), dictionary::dic()).unwrap();
}

#[test]
fn dictionary_accepts_indonesian_and_suggests_standard_words() {
    let dict = hunspell();
    for word in [
        "dan",
        "yang",
        "mengerjakan",
        "berjalan",
        "pengguna",
        "menggunakan",
        "perbaikan",
        "bukunya",
        "kirimkan",
        "lengkapi",
        "masukkan",
        "masing",
    ] {
        assert!(dict.check(word), "{word}");
    }
    for word in dictionary::extra_words() {
        assert!(dict.check(word), "{word}");
    }
    assert!(!dict.check("menggunkan"));
    let mut out = Vec::new();
    dict.suggest("menggunkan", &mut out);
    assert!(out.iter().any(|w| w == "menggunakan"), "{out:?}");
    // Sudah ditandai plugin, jadi tidak ditandai lagi oleh pemeriksa bawaan.
    assert!(dict.check("aktifitasnya") && dict.check("dirumah"));
    out.clear();
    dict.suggest("aktiftas", &mut out);
    assert!(out.iter().any(|w| w == "aktivitas"), "{out:?}");
}

#[test]
fn extra_words_are_needed() {
    let original =
        spellbook::Dictionary::new(include_str!("../data/id_ID.aff"), include_str!("../data/id_ID.dic")).unwrap();
    let known: Vec<&str> = dictionary::extra_words().filter(|w| original.check(w)).collect();
    assert!(known.is_empty(), "{known:?}");
}

/// Bentuk baku tidak ditandai lagi oleh daftar sendiri, dan tidak ada kata Inggris.
#[test]
fn word_lists_are_consistent() {
    let english: HashSet<&str> = include_str!("../../../src/crates/ide-spell/src/dict/en_US.dic")
        .lines()
        .filter_map(|l| l.split('/').next())
        .collect();
    let mut seen = HashSet::new();
    for (bad, good) in rules::entries(rules::NON_STANDARD).chain(rules::entries(rules::PREPOSITIONS)) {
        assert_eq!(bad, bad.to_lowercase());
        assert!(seen.insert(bad), "ganda: {bad}");
        assert!(!english.contains(bad), "kata Inggris: {bad}");
        assert_eq!(fixes("plaintext", good), Vec::<String>::new(), "{bad} = {good}");
    }
}

/// `cargo test --release -- --ignored --nocapture speed`; batas provider di IDE 50 ms.
#[test]
#[ignore = "pengukuran"]
fn speed() {
    let _host = MockHost::install();
    let php =
        "<?php\n// Aktifitas ini dirumah, di gunakan untuk resiko\n$a = 'Data berhasil disimpan ke basis data';\n";
    let prose = "Kegiatan ini dirumah dan di gunakan untuk aktifitas harian yang beresiko tinggi sekali.\n";
    for (language, line) in [("php", php), ("typescript", php), ("markdown", prose)] {
        let doc = doc(language, &line.repeat(200_000 / line.len()));
        let start = std::time::Instant::now();
        let n = IdSupport.diagnostics(&doc).len();
        println!("{language}: 200 KB, {n} masalah, {:?}", start.elapsed());
    }
}
