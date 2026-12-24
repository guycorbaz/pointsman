//! The words of an email. An email tells a kind and a count, in the chosen language, and
//! may link to a page of Pointsman: it names no document, queue, folder or destination
//! (INV-14), and nothing that this module receives could hold such a name.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::config::INCIDENT_KINDS;
use crate::i18n::{FluentValue, Language};
use crate::intake::Reason;
use crate::store::{IncidentCounts, IncidentKind};

/// What a digest tells: numbers, keyed by members of closed lists only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The documents that wait, the held ones included.
    pub waiting: u64,
    /// Among them, those that are held.
    pub held: u64,
    /// The files present in the inputs but not taken, per reason; no reason with zero.
    pub not_taken: BTreeMap<Reason, u64>,
    /// The open incidents, per kind.
    pub incidents: IncidentCounts,
}

impl Counts {
    /// Whether nothing waits at all.
    pub fn is_empty(&self) -> bool {
        self.waiting == 0 && self.not_taken.is_empty() && self.incidents.is_empty()
    }

    /// The open incidents in the order in which the kinds are written.
    fn incidents(&self) -> Vec<(IncidentKind, u64)> {
        let place = |kind: IncidentKind| INCIDENT_KINDS.iter().position(|it| *it == kind.as_str());
        let mut incidents = self.incidents.clone();
        incidents.sort_by_key(|(kind, _)| place(*kind));
        incidents
    }

    /// As the journal keeps them.
    pub fn to_json(&self) -> Value {
        let not_taken: serde_json::Map<String, Value> = self
            .not_taken
            .iter()
            .map(|(reason, files)| (reason.as_str().to_owned(), json!(files)))
            .collect();
        let incidents: serde_json::Map<String, Value> = self
            .incidents()
            .into_iter()
            .map(|(kind, count)| (kind.as_str().to_owned(), json!(count)))
            .collect();
        json!({
            "waiting": self.waiting,
            "held": self.held,
            "not_taken": not_taken,
            "incidents": incidents,
        })
    }
}

/// What an email is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject<'a> {
    /// Incidents of this kind opened.
    Incident(IncidentKind),
    /// New documents arrived; the count is the one of all the documents that wait.
    Arrival,
    /// What waits at this moment; the count of the content means nothing here.
    Digest(&'a Counts),
    /// The administrator tries the mail settings.
    Test,
}

/// All that an email is written from.
#[derive(Clone, Debug)]
pub struct Content<'a> {
    pub subject: Subject<'a>,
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
        Subject::Digest(counts) => {
            if counts.is_empty() {
                paragraphs.push(language.text("alert-digest-nothing"));
            } else {
                paragraphs.push(language.text("alert-digest-intro"));
                paragraphs.extend(digest(language, counts));
            }
            if let Some(link) = link("/") {
                paragraphs.push(language.text_with("alert-digest-link", [("link", link)]));
            }
            language.text("alert-digest-subject")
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

/// The three paragraphs of a digest in which something waits: the documents, the files and
/// the incidents, each with its total, and one line for each reason or kind.
fn digest(language: Language, counts: &Counts) -> [String; 3] {
    let count = |key: &str, count: u64| language.text_with(key, [("count", count)]);
    let mut documents = count("alert-digest-documents", counts.waiting);
    if counts.held > 0 {
        documents = format!("{documents} {}", count("alert-digest-held", counts.held));
    }
    let mut files = vec![count("alert-digest-files", counts.not_taken.values().sum())];
    // In the words of the overview.
    files.extend(counts.not_taken.iter().map(|(reason, files)| {
        let key = format!("input-not-taken-{}", reason.as_str().replace('_', "-"));
        format!("- {}", count(&key, *files))
    }));
    let open = counts.incidents();
    let mut incidents = vec![count(
        "alert-digest-incidents",
        open.iter().map(|(_, count)| count).sum(),
    )];
    incidents.extend(open.into_iter().map(|(kind, count)| {
        let kind = language.text(&format!("alert-kind-{}", kind.as_str().replace('_', "-")));
        let args: [(&str, FluentValue); 2] = [("count", count.into()), ("kind", kind.into())];
        format!("- {}", language.text_with("alert-digest-incident", args))
    }));
    [documents, files.join("\n"), incidents.join("\n")]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A digest in which everything waits, and one in which nothing does.
    fn digests() -> [Counts; 2] {
        let reasons = [
            Reason::Waiting,
            Reason::LowSpace,
            Reason::PossiblyIncomplete,
            Reason::Empty,
            Reason::Subfolder,
            Reason::Ignored,
            Reason::UnreadableName,
            Reason::Unreadable,
        ];
        let full = Counts {
            waiting: 5,
            held: 2,
            not_taken: reasons.into_iter().zip(1..).collect(),
            incidents: IncidentKind::ALL.into_iter().zip(1..).collect(),
        };
        [full, Counts::default()]
    }

    fn every_email(language: Language, address: Option<&str>) -> Vec<Text> {
        let digests = Box::leak(Box::new(digests()));
        let incidents = IncidentKind::ALL.into_iter().map(Subject::Incident);
        let digests = digests.iter().map(Subject::Digest);
        let subjects = incidents
            .chain([Subject::Arrival, Subject::Test])
            .chain(digests);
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
        assert_eq!(english.len(), 22);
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
        // Each kind has words of its own, and so has the digest.
        let subjects: std::collections::HashSet<_> = english.iter().map(|it| &it.subject).collect();
        assert_eq!(subjects.len(), 10);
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
                    let of_overview = [
                        "alert-test-subject",
                        "alert-arrival-subject",
                        "alert-digest-subject",
                    ];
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
