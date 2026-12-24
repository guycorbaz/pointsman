//! The whole configuration with one change, as a text for the one validator.

use super::canonical::{self, Writer};
use super::{Config, Destination, Entry, Fields, Finding, Input, Queue};

/// The field of the settings form that holds the kinds of incident: one value for each box
/// that is ticked, and an empty one that tells that the form shows the boxes.
pub const KINDS: &str = "alerts.kinds";

/// The field of the days of the digest, sent as the one of the kinds is.
pub const DAYS: &str = "alerts.digest_days";

/// The kinds of configured objects, in the order of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Destination,
    Queue,
    Input,
    Entry,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Destination, Self::Queue, Self::Input, Self::Entry];

    /// The name of its tables, which its address also uses.
    pub fn name(self) -> &'static str {
        match self {
            Self::Destination => "destination",
            Self::Queue => "queue",
            Self::Input => "input",
            Self::Entry => "entry",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// Splits the path of a finding into its object and the key inside it:
/// `entry[2].route[1].copy` is in entry 2, at `route[1].copy`.
pub fn locate(path: &str) -> Option<(Kind, usize, &str)> {
    let (kind, rest) = path.split_once('[')?;
    let (index, key) = rest.split_once(']')?;
    let key = key.strip_prefix('.').unwrap_or(key);
    Some((Kind::from_name(kind)?, index.parse().ok()?, key))
}

/// A configuration being changed. The objects that a change leaves alone keep their
/// canonical text, so they keep their values and their order.
pub struct Draft {
    /// The line of the address of Pointsman, when there is one.
    address: String,
    store: String,
    snapshot: String,
    journal: String,
    /// The table of the mail server, when there is one.
    smtp: String,
    /// The table of the alerts, unless it holds only defaults.
    alerts: String,
    /// By kind, in the order of [`Kind::ALL`].
    objects: [Vec<Object>; 4],
}

struct Object {
    id: String,
    /// The name shown.
    name: String,
    /// The id of its queue, for an entry.
    queue: Option<String>,
    /// The patterns of an input or of a destination.
    patterns: Vec<String>,
    text: String,
}

impl Draft {
    pub fn new(config: &Config) -> Self {
        let destination = |destination: &Destination| Object {
            id: destination.id.clone(),
            name: destination.name().to_owned(),
            queue: None,
            patterns: destination.exclude.clone(),
            text: canonical::destination(destination),
        };
        let queue = |queue: &Queue| Object {
            id: queue.id.clone(),
            name: queue.label.clone(),
            queue: None,
            patterns: Vec::new(),
            text: canonical::queue(queue),
        };
        let input = |input: &Input| Object {
            id: input.id.clone(),
            name: input.name().to_owned(),
            queue: None,
            patterns: input.ignore.clone(),
            text: canonical::input(input),
        };
        let entry = |entry: &Entry| Object {
            id: entry.id.clone(),
            name: entry.label.clone(),
            queue: Some(entry.queue.clone()),
            patterns: Vec::new(),
            text: canonical::entry(entry),
        };
        Self {
            address: canonical::address(config.address.as_deref()),
            store: canonical::store(&config.store),
            snapshot: canonical::snapshot(&config.snapshot),
            journal: canonical::journal(&config.journal),
            smtp: canonical::smtp(config.smtp.as_ref()),
            alerts: canonical::alerts(&config.alerts),
            objects: [
                config.destinations.iter().map(destination).collect(),
                config.queues.iter().map(queue).collect(),
                config.inputs.iter().map(input).collect(),
                config.entries.iter().map(entry).collect(),
            ],
        }
    }

    pub fn to_toml(&self) -> String {
        let objects = self.objects.iter().flatten();
        let mut text = canonical::schema();
        for part in [
            &self.address,
            &self.store,
            &self.snapshot,
            &self.journal,
            &self.smtp,
            &self.alerts,
        ] {
            text += part;
        }
        text.extend(objects.map(|object| object.text.as_str()));
        text
    }

    /// The place of the object of this id.
    pub fn position(&self, kind: Kind, id: &str) -> Option<usize> {
        self.objects(kind).iter().position(|object| object.id == id)
    }

    /// The id and the name shown of an object, as they were before the change.
    pub fn object(&self, kind: Kind, index: usize) -> Option<(&str, &str)> {
        let object = self.objects(kind).get(index)?;
        Some((&object.id, &object.name))
    }

    /// Adds an object after the others of its kind, and returns its place.
    pub fn add(&mut self, kind: Kind, fields: &Fields) -> usize {
        let id = fields.get("id").to_owned();
        self.objects_mut(kind).push(Object {
            text: fields.to_toml(kind, &id, &[]),
            name: id.clone(),
            queue: None,
            patterns: Vec::new(),
            id,
        });
        self.objects(kind).len() - 1
    }

    /// Replaces an object, which keeps its id and its place.
    pub fn replace(&mut self, kind: Kind, index: usize, fields: &Fields) {
        if let Some(object) = self.objects_mut(kind).get_mut(index) {
            object.text = fields.to_toml(kind, &object.id, &object.patterns);
        }
    }

    pub fn remove(&mut self, kind: Kind, index: usize) {
        if index < self.objects(kind).len() {
            self.objects_mut(kind).remove(index);
        }
    }

    /// Exchanges an entry with the nearest one of its queue, so that the entries of the
    /// other queues keep their places. Returns whether there was one.
    pub fn move_entry(&mut self, index: usize, up: bool) -> bool {
        let entries = self.objects_mut(Kind::Entry);
        let same_queue = |other: &usize| entries[*other].queue == entries[index].queue;
        let neighbour = if up {
            (0..index).rev().find(same_queue)
        } else {
            (index + 1..entries.len()).find(same_queue)
        };
        if let Some(neighbour) = neighbour {
            entries.swap(index, neighbour);
        }
        neighbour.is_some()
    }

    /// Replaces the address of Pointsman, `[store]`, `[snapshot]`, `[journal]`, `[smtp]` and
    /// `[alerts]`.
    pub fn set_settings(&mut self, fields: &Fields) {
        let mut address = Writer(String::new());
        fields.optional(&mut address, "address", "address");
        self.address = address.0;
        // Nothing filled in means no mail server. The security always has a choice.
        let of_server = ["host", "port", "user", "sender", "recipient"];
        let is_filled = |key: &&str| !fields.get(&format!("smtp.{key}")).trim().is_empty();
        self.smtp = String::new();
        if of_server.iter().any(is_filled) {
            let mut smtp = Writer::table("[smtp]");
            fields.optional(&mut smtp, "host", "smtp.host");
            fields.number(&mut smtp, "port", "smtp.port");
            fields.optional(&mut smtp, "security", "smtp.security");
            fields.optional(&mut smtp, "user", "smtp.user");
            fields.optional(&mut smtp, "sender", "smtp.sender");
            fields.optional(&mut smtp, "recipient", "smtp.recipient");
            self.smtp = smtp.0;
        }
        let mut alerts = Writer::table("[alerts]");
        // A form that shows the kinds always sends the field, also with no box ticked. The
        // box of the arrival email stands beside them: without them, it was not shown either.
        let shows_boxes = fields.has(KINDS);
        if shows_boxes {
            let kinds = fields.every(KINDS).filter(|kind| !kind.is_empty());
            alerts.strings("kinds", kinds);
        }
        fields.optional(&mut alerts, "language", "alerts.language");
        if shows_boxes {
            fields.flag(&mut alerts, "arrival", "alerts.arrival");
        }
        fields.number(&mut alerts, "arrival_pause", "alerts.arrival_pause");
        // By its own field: a page shown before the digest existed sends none, and must
        // not turn the digest off.
        if fields.has(DAYS) {
            let days = fields.every(DAYS).filter(|day| !day.is_empty());
            alerts.strings("digest_days", days);
        }
        fields.optional(&mut alerts, "digest_at", "alerts.digest_at");
        // As the canonical text, which leaves out what is the default. What it cannot be
        // read from stays as typed, for the validator to refuse.
        let written = super::parse_toml(&format!("schema = 1{}", alerts.0), &[]);
        self.alerts = match written {
            Ok(checked) => canonical::alerts(&checked.config.alerts),
            Err(_) => alerts.0,
        };
        let mut store = Writer::table("[store]");
        fields.number(&mut store, "min_free_mb", "store.min_free_mb");
        fields.flag(&mut store, "purge", "store.purge");
        fields.number(&mut store, "retention_days", "store.retention_days");
        fields.number(&mut store, "fingerprint_days", "store.fingerprint_days");
        self.store = store.0;
        let mut snapshot = Writer::table("[snapshot]");
        fields.flag(&mut snapshot, "enabled", "snapshot.enabled");
        fields.optional(&mut snapshot, "at", "snapshot.at");
        self.snapshot = snapshot.0;
        let mut journal = Writer::table("[journal]");
        fields.number(&mut journal, "retention_days", "journal.retention_days");
        self.journal = journal.0;
    }

    fn objects(&self, kind: Kind) -> &Vec<Object> {
        &self.objects[kind as usize]
    }

    fn objects_mut(&mut self, kind: Kind) -> &mut Vec<Object> {
        &mut self.objects[kind as usize]
    }

    /// Moves the finding about two objects to the edited one.
    ///
    /// The validator reports two equal values at the later object, and two folders one inside
    /// the other at the inner one. The configuration
    /// had none before the change, so the edited object is one of the two, and the one
    /// to correct.
    pub fn at_edited(&self, finding: &mut Finding, edited: Kind, index: usize) {
        use super::Code::{LabelDuplicate, PathChooseFolderOverlap, PathDuplicate};
        let key = match finding.code {
            LabelDuplicate => "label",
            PathDuplicate | PathChooseFolderOverlap => "path",
            _ => return,
        };
        let Some((kind, other, _)) = locate(&finding.path) else {
            return;
        };
        if kind != edited || other == index {
            return;
        }
        let named = finding.args.iter_mut().find(|(name, _)| *name == "other");
        if finding.code == PathChooseFolderOverlap {
            // It names both already, and it may be about two other objects.
            let edited = self.object(kind, index).map(|(id, _)| id);
            if named.map(|(_, id)| id.as_str()) != edited {
                return;
            }
        } else if let Some((id, _)) = self.object(kind, other)
            && let Some((_, value)) = named
        {
            *value = id.to_owned();
        }
        finding.path = format!("{}[{index}].{key}", kind.name());
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::config::{AlertSettings, Code, parse_toml, to_canonical_toml};

    const EXAMPLE: &str = include_str!("../../examples/pointsman.toml");

    fn parse(text: &str) -> Result<Config, Vec<Finding>> {
        parse_toml(text, &[PathBuf::from("/data")]).map(|checked| checked.config)
    }

    fn found(text: &str) -> Vec<(Code, String)> {
        let findings = parse(text).unwrap_err().into_iter();
        findings
            .map(|finding| (finding.code, finding.path))
            .collect()
    }

    fn fields(pairs: &[(&str, &str)]) -> Fields {
        let owned = |(name, value): &(&str, &str)| ((*name).to_owned(), (*value).to_owned());
        Fields::new(pairs.iter().map(owned).collect())
    }

    #[test]
    fn a_path_is_located() {
        for (path, expected) in [
            (
                "entry[2].route[1].copy",
                Some((Kind::Entry, 2, "route[1].copy")),
            ),
            ("input[10].queue", Some((Kind::Input, 10, "queue"))),
            ("queue[0]", Some((Kind::Queue, 0, ""))),
            ("store.min_free_mb", None),
            ("other[0].id", None),
            ("", None),
        ] {
            assert_eq!(locate(path), expected, "{path}");
        }
    }

    /// Each object written from its own form gives the same configuration.
    #[test]
    fn a_form_saved_as_it_was_shown_changes_nothing() {
        let text = EXAMPLE
            .replace("allow_delete = false", "allow_delete = true")
            .replace(
                "copy_timeout = 300",
                "file_mode = \"0664\"\nfile_group = 100\ncopy_timeout = 20",
            )
            .replace("[\"*.tmp\"]", "[\"*.tmp\", \" a b\", \"\\\"q\\\"\"]")
            .replace("Scanned documents", "« Scans » \\\"x\\\" \\\\ '''");
        let mail = "\n[smtp]\nhost = \"mail.example.org\"\nport = 465\nsecurity = \"tls\"\n\
                    user = \"mailer \\\"x\\\"\"\nsender = \"pointsman@example.org\"\n\
                    recipient = \"admin@example.org\"\n\n[alerts]\nkinds = [\"purge_failed\"]\n\
                    language = \"fr\"\n";
        let with_mail = text
            .replace(
                "schema = 1\n",
                "schema = 1\naddress = \"https://pointsman.example.org\"\n",
            )
            .replacen(
                "\n\n[[destination]]",
                &format!("\n{mail}\n[[destination]]"),
                1,
            );
        assert_ne!(with_mail, text);
        for text in [text, with_mail] {
            a_form_changes_nothing(&text);
        }
    }

    fn a_form_changes_nothing(text: &str) {
        let config = parse(text).unwrap();
        let mut draft = Draft::new(&config);
        draft.set_settings(&Fields::of_settings(&config));
        for (index, destination) in config.destinations.iter().enumerate() {
            draft.replace(Kind::Destination, index, &Fields::from(destination));
        }
        draft.replace(Kind::Queue, 0, &Fields::from(&config.queues[0]));
        draft.replace(Kind::Input, 0, &Fields::from(&config.inputs[0]));
        draft.replace(Kind::Entry, 0, &Fields::from(&config.entries[0]));
        assert_eq!(parse(&draft.to_toml()).unwrap(), config);
        assert_eq!(draft.to_toml(), to_canonical_toml(&config));
    }

    /// What the settings form sends for the emails, and the configuration that it gives.
    #[test]
    fn the_settings_form_sets_and_removes_the_mail_server_and_the_kinds() {
        let saved = |config: &Config, typed: &[(&str, &str)]| {
            let mut draft = Draft::new(config);
            draft.set_settings(&fields(typed));
            parse(&draft.to_toml())
        };
        let server = [
            ("smtp.host", " mail.example.org "),
            ("smtp.security", "starttls"),
            ("smtp.sender", "pointsman@example.org"),
            ("smtp.recipient", "admin@example.org"),
        ];
        let config = saved(&Config::default(), &server).unwrap();
        let smtp = config.smtp.clone().unwrap();
        assert_eq!((smtp.host.as_str(), smtp.port), ("mail.example.org", 587));
        // A form that does not show the kinds leaves the defaults.
        assert_eq!(config.alerts, AlertSettings::default());
        assert!(!to_canonical_toml(&config).contains("[alerts]"));

        // One empty value tells that the boxes were shown, and none ticked.
        let none = saved(&config, &[(KINDS, "")]).unwrap();
        assert!(none.alerts.kinds.is_empty());
        // Nothing of the mail server filled in: there is none any more.
        assert_eq!(none.smtp, None);
        let two = [
            (KINDS, ""),
            (KINDS, "purge_failed"),
            (KINDS, "snapshot_failed"),
        ];
        let chosen = saved(&config, &two).unwrap().alerts;
        assert_eq!(chosen.kinds, ["snapshot_failed", "purge_failed"]);

        // The arrival email and its pause: the form gives what the same keys give in a file.
        // Its box stands beside the kinds, and a browser sends nothing for a box not ticked.
        let off = [(KINDS, ""), (KINDS, "snapshot_failed")];
        let off = [&off[..], &[("alerts.arrival_pause", " 015 ")]].concat();
        let file = "schema = 1\n[alerts]\nkinds = [\"snapshot_failed\"]\narrival = false\n\
                    arrival_pause = 15\n";
        let by_form = saved(&config, &off).unwrap().alerts;
        assert_eq!(by_form, parse(file).unwrap().alerts);
        assert_eq!((by_form.arrival, by_form.arrival_pause), (false, 15));
        let on = [&off[..2], &[("alerts.arrival", "true")]].concat();
        let by_form = saved(&config, &on).unwrap().alerts;
        // An empty pause is the default one.
        assert_eq!((by_form.arrival, by_form.arrival_pause), (true, 60));

        // The days and the time of the digest: the form gives what the same keys give in a
        // file. A form that does not send the field of the days leaves them as they are.
        assert_eq!(by_form.digest_days, AlertSettings::default().digest_days);
        let days = [(DAYS, ""), (DAYS, "sun"), (DAYS, "tue")];
        let typed = [&off[..2], &days[..], &[("alerts.digest_at", "16:30")]].concat();
        let file = "schema = 1\n[alerts]\nkinds = [\"snapshot_failed\"]\narrival = false\n\
                    digest_days = [\"tue\", \"sun\"]\ndigest_at = \"16:30\"\n";
        let by_form = saved(&config, &typed).unwrap();
        assert_eq!(by_form.alerts, parse(file).unwrap().alerts);
        assert!(to_canonical_toml(&by_form).ends_with(
            "arrival = false\ndigest_days = [\"tue\", \"sun\"]\ndigest_at = \"16:30\"\n"
        ));
        // No box ticked: no digest. An empty time is the default one.
        let none = [&off[..2], &[(DAYS, "")]].concat();
        let by_form = saved(&config, &none).unwrap().alerts;
        assert!(by_form.digest_days.is_empty());
        assert_eq!(by_form.digest_at, "07:00");

        // The security alone, which always has a choice, makes no mail server.
        let only_choice = saved(&config, &[("smtp.security", "tls")]).unwrap();
        assert_eq!(only_choice.smtp, None);

        for (typed, expected) in [
            (
                vec![("smtp.host", "mail.example.org")],
                vec![
                    (Code::KeyMissing, "smtp.recipient"),
                    (Code::KeyMissing, "smtp.sender"),
                ],
            ),
            (
                vec![("smtp.sender", "a@example.org")],
                vec![
                    (Code::KeyMissing, "smtp.host"),
                    (Code::KeyMissing, "smtp.recipient"),
                ],
            ),
            (
                vec![("smtp.port", "25")],
                vec![
                    (Code::KeyMissing, "smtp.host"),
                    (Code::KeyMissing, "smtp.recipient"),
                    (Code::KeyMissing, "smtp.sender"),
                ],
            ),
            (
                [&server[..], &[("smtp.recipient", "nobody")]].concat(),
                vec![(Code::EmailInvalid, "smtp.recipient")],
            ),
            (
                vec![("address", "pointsman.example.org")],
                vec![(Code::AddressInvalid, "address")],
            ),
            (
                vec![("address", "https://a:b@pointsman.example.org")],
                vec![(Code::AddressCredentials, "address")],
            ),
            (
                vec![(KINDS, "everything")],
                vec![(Code::ValueAllowed, "alerts.kinds[0]")],
            ),
            (
                vec![("alerts.language", "de")],
                vec![(Code::ValueAllowed, "alerts.language")],
            ),
            (
                vec![("alerts.arrival_pause", "0")],
                vec![(Code::NumberRange, "alerts.arrival_pause")],
            ),
            (
                vec![("alerts.arrival_pause", "10081")],
                vec![(Code::NumberRange, "alerts.arrival_pause")],
            ),
            (
                vec![("alerts.arrival_pause", "an hour")],
                vec![(Code::ValueType, "alerts.arrival_pause")],
            ),
            (
                vec![(DAYS, ""), (DAYS, "mon"), (DAYS, "someday")],
                vec![(Code::ValueAllowed, "alerts.digest_days[1]")],
            ),
            (
                vec![("alerts.digest_at", "7 o'clock")],
                vec![(Code::TimeInvalid, "alerts.digest_at")],
            ),
        ] {
            // The later value of a field given twice is the one of the form.
            let typed: Vec<_> = typed
                .iter()
                .enumerate()
                .filter(|(index, (name, _))| {
                    [KINDS, DAYS].contains(name)
                        || !typed[index + 1..].iter().any(|(later, _)| later == name)
                })
                .map(|(_, field)| *field)
                .collect();
            let findings = saved(&Config::default(), &typed).unwrap_err();
            let found: Vec<_> = findings
                .iter()
                .map(|it| (it.code, it.path.as_str()))
                .collect();
            assert_eq!(found, expected, "{typed:?}");
        }
    }

    #[test]
    fn patterns_that_lines_cannot_show_stay_until_the_field_changes() {
        let mut config = parse(EXAMPLE).unwrap();
        let stored = ["a\nb", "c\r", "\r\nd\re", "*.tmp"].map(str::to_owned);
        config.inputs[0].ignore = stored.to_vec();
        let shown = "a\nb\nc\n\nd\ne\n*.tmp";
        let save = |ignore: &str| {
            let mut draft = Draft::new(&config);
            let path = &config.inputs[0].path;
            let typed = [
                ("path", path.as_str()),
                ("queue", "inbox"),
                ("ignore", ignore),
            ];
            draft.replace(Kind::Input, 0, &fields(&typed));
            parse(&draft.to_toml()).unwrap().inputs[0].ignore.clone()
        };
        assert_eq!(save(&stored.join("\n")), stored);
        assert_eq!(save(shown), stored);
        assert_eq!(save(&shown.replace('\n', "\r\n")), stored);
        assert_eq!(save("*.tmp\r\nc"), ["*.tmp", "c"]);
        assert!(save("").is_empty());
    }

    #[test]
    fn what_a_person_types_stays_inside_its_value() {
        let config = parse(EXAMPLE).unwrap();
        for typed in [
            "a\"\nconsumer = \"keeps",
            "\"]]\n[[queue]]\nid = \"x\"",
            "\\",
            "\\\"",
            "'''\"\"\"",
            "]]",
            "\r\n\u{0}\u{7f}\u{85}",
            "# } {",
        ] {
            let mut draft = Draft::new(&config);
            let path = format!("/nas/{typed}x");
            let index = draft.add(
                Kind::Destination,
                &fields(&[
                    ("id", "odd"),
                    ("path", &path),
                    ("marker", typed),
                    ("copy_timeout", typed),
                    ("consumer", typed),
                ]),
            );
            assert_eq!(
                found(&draft.to_toml()),
                [
                    (Code::ValueAllowed, format!("destination[{index}].consumer")),
                    (
                        Code::ValueType,
                        format!("destination[{index}].copy_timeout")
                    ),
                ],
                "{typed:?}"
            );

            let mut draft = Draft::new(&config);
            let index = draft.add(
                Kind::Destination,
                &fields(&[("id", "odd"), ("path", &path), ("marker", typed)]),
            );
            let mut expected = config.clone();
            let changed = parse(&draft.to_toml()).unwrap();
            let added = changed.destinations[index].clone();
            assert_eq!(added.path, path);
            assert_eq!(added.marker.as_deref(), Some(typed));
            expected.destinations.push(added);
            assert_eq!(changed, expected, "{typed:?}");

            let mut draft = Draft::new(&config);
            draft.replace(
                Kind::Entry,
                0,
                &fields(&[
                    ("queue", "inbox"),
                    ("label", "L"),
                    ("description", "D"),
                    ("route[0].copy", typed),
                ]),
            );
            assert_eq!(
                found(&draft.to_toml()),
                [(Code::RefDestination, "entry[0].route[0].copy".to_owned())],
                "{typed:?}"
            );
        }
    }

    #[test]
    fn a_number_field_takes_what_is_typed() {
        for (typed, expected) in [
            ("20", Ok(20)),
            (" 020 ", Ok(20)),
            ("+20", Ok(20)),
            ("", Ok(300)),
            ("ten", Err(Code::ValueType)),
            ("1 0", Err(Code::ValueType)),
            ("10.5", Err(Code::ValueType)),
            ("-", Err(Code::ValueType)),
            ("0x20", Err(Code::ValueType)),
            ("-20", Err(Code::NumberRange)),
            ("0", Err(Code::NumberRange)),
            ("99999999999999999999999", Err(Code::NumberRange)),
        ] {
            let mut draft = Draft::new(&Config::default());
            draft.add(
                Kind::Destination,
                &fields(&[("id", "a"), ("path", "/a"), ("copy_timeout", typed)]),
            );
            let saved = parse(&draft.to_toml());
            match expected {
                Ok(number) => {
                    assert_eq!(saved.unwrap().destinations[0].copy_timeout, number);
                }
                Err(code) => assert_eq!(saved.unwrap_err()[0].code, code, "{typed:?}"),
            }
        }
    }

    #[test]
    fn an_entry_moves_past_the_nearest_one_of_its_queue() {
        let mut text = "schema = 1\n".to_owned();
        for queue in ["p", "q"] {
            text += &format!("[[queue]]\nid = \"{queue}\"\nlabel = \"{queue}\"\n");
        }
        text += "[[destination]]\nid = \"d\"\npath = \"/d\"\n";
        for (id, queue) in [("a", "p"), ("b", "q"), ("c", "p"), ("d", "q")] {
            text += &format!(
                "[[entry]]\nid = \"{id}\"\nqueue = \"{queue}\"\nlabel = \"{id}\"\n\
                 description = \"x\"\nroute = [{{ copy = \"d\" }}, {{ release = true }}]\n"
            );
        }
        let config = parse(&text).unwrap();
        for (index, up, expected) in [
            (2, true, "cbad"),
            (0, false, "cbad"),
            (1, false, "adcb"),
            (0, true, "abcd"),
            (1, true, "abcd"),
            (3, false, "abcd"),
        ] {
            let mut draft = Draft::new(&config);
            assert_eq!(draft.move_entry(index, up), expected != "abcd");
            let moved = parse(&draft.to_toml()).unwrap();
            let order: String = moved.entries.iter().map(|e| e.id.as_str()).collect();
            assert_eq!(order, expected, "{index} {up}");
        }
    }

    #[test]
    fn a_duplicate_is_reported_at_the_edited_object() {
        let config = parse(EXAMPLE).unwrap();
        let mut draft = Draft::new(&config);
        let path = &config.destinations[1].path;
        draft.replace(Kind::Destination, 0, &fields(&[("path", path)]));
        let mut finding = parse(&draft.to_toml()).unwrap_err().remove(0);
        assert_eq!(finding.path, "destination[1].path");
        draft.at_edited(&mut finding, Kind::Destination, 0);
        assert_eq!(finding.path, "destination[0].path");
        let other = ("other", "archive-consume".to_owned());
        assert!(finding.args.contains(&other), "{finding:?}");
    }
}
