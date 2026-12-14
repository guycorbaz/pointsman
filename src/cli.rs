//! The repair command `pointsman config import [--confirm-purge] -`, for when the web page
//! cannot help.

use std::io::Read;

use crate::auth::ConfigActor;
use crate::config::{self, Finding, IMPORT_LIMIT, Severity, quote};
use crate::i18n::Language;
use crate::store::{Activation, ActivationError, Source, Store};

const LANGUAGE: Language = Language::English;

/// The option that stands for the confirmation of a page.
pub const CONFIRM_PURGE: &str = "--confirm-purge";

/// Checks and activates the configuration read from `input`. One that deletes earlier than
/// the active one needs `is_confirmed`.
pub fn import(store: &Store, input: impl Read, is_confirmed: bool) -> Result<(), String> {
    let mut bytes = Vec::new();
    input
        .take(IMPORT_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read the configuration: {error}"))?;
    if bytes.len() > IMPORT_LIMIT {
        return Err(LANGUAGE.text("import-too-large"));
    }

    let lossy = String::from_utf8_lossy(&bytes);
    let text = config::decode(&bytes).map_err(|finding| refuse(&[finding], &lossy))?;
    let mut checked = config::parse_toml(text, store.data_folders())
        .map_err(|findings| refuse(&findings, text))?;
    config::check_folders(&mut checked);
    print(&checked.warnings, text);

    let actor = ConfigActor::cli();
    let result = if is_confirmed {
        store.activate_confirmed(text, Source::Cli, None, &actor)
    } else {
        store.activate_revision(text, Source::Cli, None, &actor)
    };
    let message = match result {
        Ok(Activation::Added { number }) => {
            LANGUAGE.text_with("import-done", [("number", number.to_string())])
        }
        Ok(Activation::Unchanged { .. }) => LANGUAGE.text("import-no-change"),
        Err(ActivationError::Refused(findings)) => return Err(refuse(&findings, text)),
        Err(ActivationError::Unconfirmed(warning)) => {
            for text in warning.texts(LANGUAGE) {
                eprintln!("{text}");
            }
            return Err(LANGUAGE.text_with("import-purge-unconfirmed", [("option", CONFIRM_PURGE)]));
        }
        Err(ActivationError::Store(error)) => return Err(error.to_string()),
    };
    println!("{message}");
    Ok(())
}

/// Prints every error, and returns the closing message.
fn refuse(findings: &[Finding], text: &str) -> String {
    print(findings, text);
    LANGUAGE.text_with("import-errors-title", [("count", findings.len())])
}

fn print(findings: &[Finding], text: &str) {
    let source: Vec<&str> = text.lines().collect();
    for finding in findings {
        let severity = match finding.code.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let message = LANGUAGE.text_with(&finding.message_key(), finding.message_args());
        let place = match finding.line {
            // About the documents, not about a line of the file.
            None => String::new(),
            Some(line) if finding.path.is_empty() => format!("line {line}: "),
            Some(line) => format!("line {line}, {}: ", finding.path),
        };
        eprintln!("{place}{severity} {}: {message}", finding.code.as_str());
        let index = finding.line.and_then(|line| line.checked_sub(1));
        if let Some(source) = index.and_then(|index| source.get(index)) {
            eprintln!("    {}", quote(source.trim()));
        }
    }
}
