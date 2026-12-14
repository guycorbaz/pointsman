//! Times, sizes and file names in words.

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::config::quote;
use crate::i18n::Language;
use crate::store::Routing;

const KIB: u64 = 1024;
const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// Longest file name shown whole, and what is kept of each end of a longer one.
const LONGEST_NAME: usize = 60;
const NAME_START: usize = 38;
const NAME_END: usize = 20;

/// A stored time, in the time zone of the container.
pub fn time(language: Language, stored: &str) -> String {
    time_in(language, stored, &TimeZone::system())
}

fn time_in(language: Language, stored: &str, zone: &TimeZone) -> String {
    match stored.parse() {
        Ok(time) => in_words(language, "date-time", time, zone),
        Err(_) => quote(stored),
    }
}

/// The day of a time, in the time zone of the container.
pub fn date(language: Language, time: Timestamp) -> String {
    in_words(language, "date", time, &TimeZone::system())
}

fn in_words(language: Language, key: &str, time: Timestamp, zone: &TimeZone) -> String {
    let time = time.to_zoned_datetime(zone.clone());
    language.text_with(
        key,
        [
            ("day", time.day().to_string()),
            ("month", format!("m{}", time.month())),
            ("year", time.year().to_string()),
            ("time", time.strftime("%H:%M").to_string()),
        ],
    )
}

/// A text for an address or a header.
pub fn percent_encoded(text: &str) -> String {
    let encoded = text.bytes().map(|byte| match byte {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
            char::from(byte).to_string()
        }
        _ => format!("%{byte:02X}"),
    });
    encoded.collect()
}

/// How long ago something happened: in minutes, then hours, then days.
pub fn age(language: Language, since: Timestamp, now: Timestamp) -> String {
    let seconds = now.as_second() - since.as_second();
    let (key, count) = match seconds {
        ..MINUTE => return language.text("age-now"),
        MINUTE..HOUR => ("age-minutes", seconds / MINUTE),
        _ if seconds < 2 * DAY => ("age-hours", seconds / HOUR),
        _ => ("age-days", seconds / DAY),
    };
    language.text_with(key, [("count", count)])
}

pub fn size(language: Language, bytes: u64) -> String {
    let units = [
        ("gib", KIB * KIB * KIB),
        ("mib", KIB * KIB),
        ("kib", KIB),
        ("b", 1),
    ];
    let (unit, scale) = units
        .into_iter()
        .find(|(_, scale)| bytes >= *scale)
        .unwrap_or(("b", 1));
    // Rounded down: space that is not there must not be announced.
    let tenths = u128::from(bytes) * 10 / u128::from(scale);
    let (whole, tenth) = (tenths / 10, tenths % 10);
    let value = if tenth == 0 || whole >= 100 {
        whole.to_string()
    } else {
        let point = match language {
            Language::English => '.',
            Language::French => ',',
        };
        format!("{whole}{point}{tenth}")
    };
    language.text_with("size", [("unit", unit.to_owned()), ("value", value)])
}

/// An entry, with the folder that was chosen for it.
pub fn entry(label: &str, folder: Option<&str>) -> String {
    match folder {
        Some(folder) => format!("{label} › {}", quote(folder)),
        None => label.to_owned(),
    }
}

/// What a person chose for a routing.
pub fn choice(routing: &Routing) -> String {
    entry(&routing.entry_label, routing.folder.as_deref())
}

/// A file name without control character, shortened in the middle: its end often
/// tells more than its middle.
pub fn short_name(name: &str) -> String {
    let name = quote(name);
    let length = name.chars().count();
    if length <= LONGEST_NAME {
        return name;
    }
    let start: String = name.chars().take(NAME_START).collect();
    let end: String = name.chars().skip(length - NAME_END).collect();
    format!("{start}…{end}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_time_is_shown_in_the_zone_of_the_container() {
        let zurich = TimeZone::get("Europe/Zurich").unwrap();
        for (language, zone, expected) in [
            (Language::English, &zurich, "1 Jan 2027, 00:30"),
            (Language::French, &zurich, "1 janv. 2027, 00:30"),
            (Language::English, &TimeZone::UTC, "31 Dec 2026, 23:30"),
            (Language::French, &TimeZone::UTC, "31 déc. 2026, 23:30"),
        ] {
            let shown = time_in(language, "2026-12-31T23:30:00.123Z", zone);
            assert_eq!(shown, expected);
        }
        assert_eq!(time_in(Language::English, "broken", &zurich), "broken");
    }

    #[test]
    fn an_age_is_in_minutes_then_hours_then_days() {
        let since: Timestamp = "2026-12-01T00:00:00Z".parse().unwrap();
        for (seconds, english, french) in [
            (-5, "less than 1 minute", "moins d'une minute"),
            (59, "less than 1 minute", "moins d'une minute"),
            (60, "1 minute", "1 minute"),
            (3599, "59 minutes", "59 minutes"),
            (3600, "1 hour", "1 heure"),
            (2 * DAY - 1, "47 hours", "47 heures"),
            (2 * DAY, "2 days", "2 jours"),
            (400 * DAY, "400 days", "400 jours"),
        ] {
            let now = Timestamp::from_second(since.as_second() + seconds).unwrap();
            assert_eq!(age(Language::English, since, now), english);
            assert_eq!(age(Language::French, since, now), french);
        }
    }

    #[test]
    fn a_size_has_the_units_and_the_decimal_mark_of_the_language() {
        for (bytes, english, french) in [
            (0, "0 B", "0 o"),
            (1023, "1023 B", "1023 o"),
            (1536, "1.5 KiB", "1,5 Kio"),
            (421_888, "412 KiB", "412 Kio"),
            (5 * KIB * KIB, "5 MiB", "5 Mio"),
            (2 * KIB * KIB * KIB - 1, "1.9 GiB", "1,9 Gio"),
        ] {
            assert_eq!(size(Language::English, bytes), english);
            assert_eq!(size(Language::French, bytes), french);
        }
    }

    #[test]
    fn a_long_name_loses_its_middle() {
        assert_eq!(short_name("a\nb.pdf"), "a\u{fffd}b.pdf");
        let long = format!("start-{}-end.pdf", "é".repeat(80));
        let short = short_name(&long);
        assert!(short.starts_with("start-é") && short.ends_with("é-end.pdf"));
        assert_eq!(short.chars().count(), 59);
    }
}
