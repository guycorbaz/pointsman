use std::borrow::Cow;
use std::collections::HashMap;

pub use fluent_templates::fluent_bundle::FluentValue;
use fluent_templates::{LanguageIdentifier, Loader, langid, static_loader};

static_loader! {
    static LOCALES = {
        locales: "./locales",
        fallback_language: "en",
        // The isolation marks would end up as invisible characters in the page.
        customise: |bundle| bundle.set_use_isolating(false),
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    French,
}

impl Language {
    /// Chooses the language from an `Accept-Language` value: French or English,
    /// whichever has the higher weight, the first one on a tie, English otherwise.
    pub fn negotiate(accept_language: &str) -> Self {
        let mut best = (Self::English, 0.0);
        for (language, weight) in accept_language.split(',').filter_map(parse_range) {
            if weight > best.1 {
                best = (language, weight);
            }
        }
        best.0
    }

    /// The value of the HTML `lang` attribute.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
        }
    }

    pub fn text(self, key: &str) -> String {
        LOCALES.lookup(&self.identifier(), key)
    }

    pub fn text_with<'a, V: Into<FluentValue<'a>>>(
        self,
        key: &str,
        arguments: impl IntoIterator<Item = (&'static str, V)>,
    ) -> String {
        let arguments: HashMap<Cow<'static, str>, FluentValue> = arguments
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        LOCALES.lookup_with_args(&self.identifier(), key, &arguments)
    }

    fn identifier(self) -> LanguageIdentifier {
        match self {
            Self::English => langid!("en"),
            Self::French => langid!("fr"),
        }
    }
}

/// Reads one range such as `fr-CH;q=0.8`; `None` when malformed or not a UI language.
fn parse_range(range: &str) -> Option<(Language, f32)> {
    let (tag, weight) = match range.split_once(';') {
        None => (range, 1.0),
        Some((tag, parameter)) => {
            let (name, value) = parameter.split_once('=')?;
            let weight: f32 = value.trim().parse().ok()?;
            if !name.trim().eq_ignore_ascii_case("q") || !(0.0..=1.0).contains(&weight) {
                return None;
            }
            (tag, weight)
        }
    };
    let primary = tag.trim().split('-').next()?;
    if primary.eq_ignore_ascii_case("fr") {
        Some((Language::French, weight))
    } else if primary.eq_ignore_ascii_case("en") {
        Some((Language::English, weight))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use fluent_syntax::ast::Entry;

    use super::*;

    #[test]
    fn french_is_chosen_by_weight_then_order() {
        for header in [
            "fr",
            "fr-CH, en;q=0.5",
            "FR-ch",
            "en;q=0.5, fr;q=0.9",
            "de, fr;q=0.2",
            "fr, en",
        ] {
            assert_eq!(Language::negotiate(header), Language::French, "{header:?}");
        }
    }

    #[test]
    fn english_is_chosen_otherwise() {
        for header in [
            "",
            "de",
            "*",
            "en, fr",
            "en-GB, fr;q=0.9",
            "fr;q=0",
            "fr;q=abc",
            "fr;q=2",
            "fr;q=NaN",
            "fr;q",
            "french",
            ";;,=,q=1",
        ] {
            assert_eq!(Language::negotiate(header), Language::English, "{header:?}");
        }
    }

    /// Each text of a file as it is written, with its key.
    fn texts(language: &str, file: &str) -> Vec<(String, String)> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("locales")
            .join(language)
            .join(file);
        let source = fs::read_to_string(path).unwrap();
        let mut texts = Vec::new();
        for line in source.lines().filter(|line| !line.starts_with('#')) {
            if let Some((key, text)) = line.split_once(" = ") {
                texts.push((key.trim().to_owned(), text.to_owned()));
            }
        }
        texts
    }

    #[test]
    fn the_sentences_of_the_help_are_short() {
        for language in ["en", "fr"] {
            let texts = texts(language, "help.ftl");
            assert!(!texts.is_empty());
            for (key, text) in texts {
                for sentence in text.split(". ") {
                    let words = sentence
                        .split_whitespace()
                        .filter(|word| word.contains(char::is_alphanumeric))
                        .count();
                    assert!(words <= 25, "{language} {key}: {words} words: {sentence}");
                }
            }
        }
    }

    /// Every message (`key`) and attribute (`key.attribute`) of one language.
    fn keys(language: &str) -> BTreeSet<String> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("locales")
            .join(language);
        let mut keys = BTreeSet::new();
        for file in fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            let source = fs::read_to_string(&path).unwrap();
            let resource = fluent_syntax::parser::parse(source.as_str())
                .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", path.display()));
            for entry in resource.body {
                let Entry::Message(message) = entry else {
                    continue;
                };
                if message.value.is_some() {
                    keys.insert(message.id.name.to_owned());
                }
                for attribute in message.attributes {
                    keys.insert(format!("{}.{}", message.id.name, attribute.id.name));
                }
            }
        }
        keys
    }

    #[test]
    fn every_key_exists_in_both_languages() {
        let (english, french) = (keys("en"), keys("fr"));
        assert!(!english.is_empty());
        let only_english: Vec<_> = english.difference(&french).collect();
        let only_french: Vec<_> = french.difference(&english).collect();
        assert!(
            only_english.is_empty() && only_french.is_empty(),
            "missing from locales/fr: {only_english:?}; missing from locales/en: {only_french:?}"
        );
    }
}
