//! The words of an email. An email tells a kind and a count, in the chosen language, and
//! may link to a page of Pointsman: it names no document, queue, folder or destination
//! (INV-14), and nothing that this module receives could hold such a name.

use crate::i18n::{FluentValue, Language};
use crate::store::IncidentKind;

/// What an email is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// Incidents of this kind opened.
    Incident(IncidentKind),
    /// New documents arrived; the count is the one of all the documents that wait.
    Arrival,
    /// The administrator tries the mail settings.
    Test,
}

/// All that an email is written from.
#[derive(Clone, Debug)]
pub struct Content<'a> {
    pub subject: Subject,
    /// How many things the email is about.
    pub count: u64,
    pub language: Language,
    /// The address under which people open Pointsman, when the configuration has one.
    pub address: Option<&'a str>,
}

/// An email in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub subject: String,
    pub body: String,
}

/// Writes an email. Its link leads to the page that shows what the email reports, and holds
/// no identifier.
pub fn write(content: &Content) -> Text {
    let language = content.language;
    let link = |page: &str| {
        let address = content.address?.trim_end_matches('/');
        Some(format!("{address}{page}"))
    };
    let mut paragraphs = Vec::new();
    let subject = match content.subject {
        Subject::Incident(kind) => {
            let kind = kind.as_str().replace('_', "-");
            let kind = language.text(&format!("alert-kind-{kind}"));
            let args: [(&str, FluentValue); 2] = [
                ("count", content.count.into()),
                ("kind", kind.as_str().into()),
            ];
            paragraphs.push(language.text_with("alert-incident", args));
            paragraphs.push(language.text("alert-incident-next"));
            if let Some(link) = link("/incidents") {
                paragraphs.push(language.text_with("alert-incident-link", [("link", link)]));
            }
            language.text_with("alert-incident-subject", [("kind", kind)])
        }
        Subject::Arrival => {
            paragraphs.push(language.text_with("alert-arrival", [("count", content.count)]));
            if let Some(link) = link("/") {
                paragraphs.push(language.text_with("alert-arrival-link", [("link", link)]));
            }
            language.text("alert-arrival-subject")
        }
        Subject::Test => {
            paragraphs.push(language.text("alert-test"));
            if let Some(link) = link("/") {
                paragraphs.push(language.text_with("alert-test-link", [("link", link)]));
            }
            language.text("alert-test-subject")
        }
    };
    paragraphs.push(language.text("alert-footer"));
    Text {
        subject,
        body: paragraphs.join("\n\n") + "\n",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_email(language: Language, address: Option<&str>) -> Vec<Text> {
        let incidents = IncidentKind::ALL.into_iter().map(Subject::Incident);
        let subjects = incidents.chain([Subject::Arrival, Subject::Test]);
        let email = |subject| {
            let counts = [1, 3].into_iter();
            counts.map(move |count| {
                write(&Content {
                    subject,
                    count,
                    language,
                    address,
                })
            })
        };
        subjects.flat_map(email).collect()
    }

    #[test]
    fn every_email_has_its_words_in_both_languages() {
        let english = every_email(Language::English, None);
        let french = every_email(Language::French, None);
        assert_eq!(english.len(), 18);
        for (english, french) in english.iter().zip(&french) {
            for text in [english, french] {
                for part in [&text.subject, &text.body] {
                    assert!(!part.contains("Unknown localization"), "{part}");
                    assert!(!part.contains("{$") && !part.contains("{ $"), "{part}");
                }
                assert!(text.subject.starts_with("Pointsman"), "{}", text.subject);
                assert!(!text.subject.contains('\n'));
            }
            assert_ne!(english.subject, french.subject);
            assert_ne!(english.body, french.body);
        }
        // Each kind has words of its own.
        let subjects: std::collections::HashSet<_> = english.iter().map(|it| &it.subject).collect();
        assert_eq!(subjects.len(), 9);
    }

    #[test]
    fn an_email_links_to_its_page_only_with_the_address() {
        for language in [Language::English, Language::French] {
            for text in every_email(language, None) {
                assert!(!text.body.contains("http"), "{}", text.body);
            }
            for address in [
                "https://pointsman.example.org",
                "https://pointsman.example.org/",
            ] {
                for text in every_email(language, Some(address)) {
                    let links: Vec<&str> = text
                        .body
                        .split_whitespace()
                        .filter(|word| word.starts_with("http"))
                        .collect();
                    let of_overview = ["alert-test-subject", "alert-arrival-subject"];
                    let expected = if of_overview
                        .iter()
                        .any(|it| text.subject == language.text(it))
                    {
                        "https://pointsman.example.org/"
                    } else {
                        "https://pointsman.example.org/incidents"
                    };
                    assert_eq!(links, [expected], "{}", text.body);
                }
            }
        }
    }
}
