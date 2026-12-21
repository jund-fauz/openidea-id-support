//! Koreksi bahasa Indonesia untuk OpenIDEA. Ejaan umum tetap dikerjakan
//! pemeriksa bawaan memakai kamus dari plugin ini; plugin hanya memeriksa yang
//! tidak bisa dinilai kamus: kata tidak baku dan penulisan di/ke.

pub mod dictionary;
pub mod regions;
pub mod rules;

use openidea_plugin::diagnostics::DiagnosticsProvider;
use openidea_plugin::providers::{CodeAction, Document, Providers};
use openidea_plugin::{
    Context, Diagnostic, Error, Invocation, NotificationAction, NotificationLevel, Plugin, Position, Range, Severity,
    TextEdit, host, register_plugin,
};
use rules::{Finding, Options, Rule};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DICTIONARY_KEY: &str = "dictionary-version";
const WHERE: &str = "Settings › Editor › Natural Languages › Spelling › Custom dictionaries";

#[derive(Default)]
struct IdSupport;

fn dictionary_path() -> Result<String, Error> {
    Ok(format!("{}/id_ID.dic", host::fs::plugin_dir()?.replace('\\', "/")))
}

/// Menulis kamus kalau belum ada atau berasal dari versi lain; `true` saat pemasangan pertama.
fn install_dictionary() -> Result<bool, Error> {
    let path = dictionary_path()?;
    let installed = host::storage::get(DICTIONARY_KEY)?;
    if installed.as_deref() == Some(VERSION) && host::fs::stat(&path).is_ok() {
        return Ok(false);
    }
    let aff = format!("{}.aff", path.trim_end_matches(".dic"));
    host::fs::write_file(&aff, &dictionary::aff())?;
    host::fs::write_file(&path, &dictionary::dic())?;
    host::storage::set(DICTIONARY_KEY, VERSION)?;
    Ok(installed.is_none())
}

fn options() -> Options {
    let on = |key| host::setting_bool(key).unwrap_or(true);
    Options {
        non_standard: on("nonStandardWords"),
        prepositions: on("prepositions"),
        ignored: host::setting_string("ignoredWords")
            .unwrap_or_default()
            .split([',', '\n'])
            .map(|w| w.trim().to_lowercase())
            .filter(|w| !w.is_empty())
            .collect(),
    }
}

/// Masalah di dokumen beserta posisinya di editor.
fn findings(doc: &Document) -> Vec<(Range, Finding)> {
    if !regions::is_prose(&doc.language) && host::setting_bool("code") == Some(false) {
        return Vec::new();
    }
    let regions = regions::regions(&doc.language, &doc.text);
    // Offset selalu naik, jadi baris dan kolom cukup dihitung sekali jalan.
    let mut offset = 0;
    let mut at = Position::default();
    let mut position = |target: usize| {
        for c in doc.text[offset..target].chars() {
            if c == '\n' {
                at = Position::new(at.line + 1, 0);
            } else {
                at.character += c.len_utf16() as u32;
            }
        }
        offset = target;
        at
    };
    rules::check(&doc.text, &regions, &options())
        .into_iter()
        .map(|f| (Range::new(position(f.span.start), position(f.span.end)), f))
        .collect()
}

fn message(original: &str, finding: &Finding) -> String {
    let good = &finding.replacement;
    match finding.rule {
        Rule::NonStandard => format!("'{original}' tidak baku; bentuk bakunya '{good}'"),
        Rule::Preposition => format!("Penulisan '{original}' keliru; seharusnya '{good}'"),
        Rule::Repeated => format!("Kata '{good}' tertulis dua kali"),
    }
}

impl DiagnosticsProvider for IdSupport {
    fn diagnostics(&mut self, doc: &Document) -> Vec<Diagnostic> {
        findings(doc)
            .into_iter()
            .map(|(range, f)| {
                let text = message(&doc.text[f.span.clone()], &f);
                let mut problem = Diagnostic::new(range, Severity::Info, text).code(f.rule.code());
                problem.source = Some("Bahasa Indonesia".into());
                problem
            })
            .collect()
    }
}

impl Providers for IdSupport {
    fn code_actions(&mut self, doc: &Document, selection: Range) -> Vec<CodeAction> {
        let all = findings(doc);
        let edit = |(range, f): &(Range, Finding)| TextEdit { range: *range, text: f.replacement.clone() };
        let action = |title: String, preferred, edits| CodeAction {
            title,
            kind: Some("quickfix".into()),
            preferred,
            edits: vec![(doc.path.clone(), edits)],
            data: None,
        };
        let mut out: Vec<CodeAction> = all
            .iter()
            .filter(|(r, _)| r.start <= selection.end && selection.start <= r.end)
            .map(|item| action(format!("Ganti dengan '{}'", item.1.replacement), true, vec![edit(item)]))
            .collect();
        if !out.is_empty() && all.len() > 1 {
            let title = format!("Perbaiki semua masalah bahasa Indonesia di berkas ini ({})", all.len());
            out.push(action(title, false, all.iter().map(edit).collect()));
        }
        out
    }
}

impl Plugin for IdSupport {
    fn activate(&mut self, _: &Context) -> Result<(), Error> {
        if install_dictionary()? {
            let body = format!("Tambahkan path kamus ini sekali di {WHERE}:\n{}", dictionary_path()?);
            let copy = NotificationAction::new("Salin path kamus", "copy-dictionary-path");
            host::notify_with_actions(NotificationLevel::Info, "Kamus bahasa Indonesia siap", &body, &[copy])?;
        }
        Ok(())
    }

    fn run_command(&mut self, id: &str, _: &Invocation, _: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            "copy-dictionary-path" => {
                install_dictionary()?;
                let path = dictionary_path()?;
                // Izin papan klip opsional; tanpa izin, path ditampilkan saja.
                match host::copy_to_clipboard(&path) {
                    Ok(()) => {
                        host::notify(NotificationLevel::Info, "Path kamus disalin", &format!("Tempel di {WHERE}."));
                    }
                    Err(_) => host::notify(NotificationLevel::Info, "Path kamus bahasa Indonesia", &path),
                }
                Ok(Some(path))
            }
            _ => Err(Error::NotFound(id.into())),
        }
    }
}

register_plugin!(IdSupport, diagnostics, providers);

#[cfg(test)]
mod tests;
