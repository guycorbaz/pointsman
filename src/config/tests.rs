use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::*;
use crate::i18n::Language;

const DATA: &str = "/data";

fn parse(text: &str) -> Result<Checked, Vec<Finding>> {
    parse_toml(text, &[PathBuf::from(DATA)])
}

/// A configuration without finding. Line numbers matter to the cases below.
const VALID: &str = r#"schema = 1
[[destination]]
id = "archive"
path = "/nas/archive"
[[queue]]
id = "inbox"
label = "Inbox"
[[input]]
id = "scans"
path = "/nas/scans"
queue = "inbox"
[[entry]]
id = "file-it"
queue = "inbox"
label = "File it"
description = "Copies to the archive"
route = [
  { copy = "archive" },
  { release = true },
]
"#;

/// `VALID` with one line replaced, or added when `line` is after the last one.
fn with_line(line: usize, replacement: &str) -> String {
    let mut lines: Vec<&str> = VALID.lines().collect();
    if line > lines.len() {
        lines.push(replacement);
    } else {
        lines[line - 1] = replacement;
    }
    lines.join("\n")
}

fn summary(findings: &[Finding]) -> Vec<(&'static str, usize, &str)> {
    findings
        .iter()
        .map(|finding| {
            let line = finding.line.unwrap();
            (finding.code.as_str(), line, finding.path.as_str())
        })
        .collect()
}

/// One rule broken: the line replaced in `VALID`, and the findings it gives.
struct Case(
    usize,
    String,
    &'static [(&'static str, usize, &'static str)],
);

fn error_cases() -> Vec<Case> {
    let case = |line, text: &str, findings| Case(line, text.to_owned(), findings);
    vec![
        case(
            4,
            "path = \"/nas/archive\"\nsubfolder = \"new\"",
            &[(
                "subfolder.needs_choose_folder",
                5,
                "destination[0].subfolder",
            )],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nexclude = [\"old\"]",
            &[("exclude.needs_choose_folder", 5, "destination[0].exclude")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nchoose_folder = \"yes\"",
            &[("value.type", 5, "destination[0].choose_folder")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nchoose_folder = true\nexclude = [\"old\", \"[a\"]",
            &[("glob.invalid", 6, "destination[0].exclude[1]")],
        ),
        case(
            18,
            "  { copy = \"archive\" },\n  { copy = \"projects\" },",
            &[("ref.destination", 19, "entry[0].route[1].copy")],
        ),
        case(1, "", &[("schema.missing", 1, "schema")]),
        case(1, "schema = 99", &[("schema.unsupported", 1, "schema")]),
        case(1, "schema = \"1\"", &[("value.type", 1, "schema")]),
        case(1, "schema = 1\ntypo = 2", &[("key.unknown", 2, "typo")]),
        case(
            11,
            "queue = \"inbox\"\nscan_intervall = 5",
            &[("key.unknown", 12, "input[0].scan_intervall")],
        ),
        case(4, "", &[("key.missing", 2, "destination[0].path")]),
        case(7, "", &[("key.missing", 5, "queue[0].label")]),
        case(16, "", &[("key.missing", 12, "entry[0].description")]),
        case(1, "schema = 1\nstore = 5", &[("value.type", 2, "store")]),
        case(
            1,
            "schema = 1\nsnapshot = { enabled = \"yes\" }",
            &[("value.type", 2, "snapshot.enabled")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nconsumer = \"eats\"",
            &[("value.allowed", 5, "destination[0].consumer")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\non_name_taken = \"overwrite\"",
            &[("value.allowed", 5, "destination[0].on_name_taken")],
        ),
        case(9, "id = \"Scans\"", &[("id.invalid", 9, "input[0].id")]),
        case(9, "id = \"a--b\"", &[("id.invalid", 9, "input[0].id")]),
        case(9, "id = \"\"", &[("id.invalid", 9, "input[0].id")]),
        Case(
            9,
            format!("id = \"{}\"", "a".repeat(49)),
            &[("id.invalid", 9, "input[0].id")],
        ),
        case(
            7,
            "label = \"Inbox\"\n[[queue]]\nid = \"inbox\"\nlabel = \"Again\"",
            &[("id.duplicate", 9, "queue[1].id")],
        ),
        case(
            21,
            "[[entry]]\nid = \"other\"\nqueue = \"inbox\"\nlabel = \" File it \"\ndescription = \"x\"\nroute = [{ copy = \"archive\" }, { release = true }]",
            &[("label.duplicate", 24, "entry[1].label")],
        ),
        case(
            15,
            "label = \"  \"",
            &[("text.empty", 15, "entry[0].label")],
        ),
        case(
            16,
            "description = \"\"",
            &[("text.empty", 16, "entry[0].description")],
        ),
        Case(
            15,
            format!("label = \"{}\"", "é".repeat(81)),
            &[("text.too_long", 15, "entry[0].label")],
        ),
        Case(
            16,
            format!("description = \"{}\"", "é".repeat(201)),
            &[("text.too_long", 16, "entry[0].description")],
        ),
        case(
            16,
            "description = \"two\\nlines\"",
            &[("text.multiline", 16, "entry[0].description")],
        ),
        case(
            11,
            "queue = \"inbox\"\nscan_interval = 1",
            &[("number.range", 12, "input[0].scan_interval")],
        ),
        case(
            11,
            "queue = \"inbox\"\nreappear_days = 99999999999999999999",
            &[("number.range", 12, "input[0].reappear_days")],
        ),
        case(
            1,
            "schema = 1\nstore.min_free_mb = 99",
            &[("number.range", 2, "store.min_free_mb")],
        ),
        case(
            1,
            "schema = 1\nstore.retention_days = 6\nstore.fingerprint_days = -1\njournal.retention_days = 6",
            &[
                ("retention.floor", 2, "store.retention_days"),
                ("retention.floor", 3, "store.fingerprint_days"),
                ("retention.floor", 4, "journal.retention_days"),
            ],
        ),
        case(
            1,
            "schema = 1\nstore.retention_days = 36501\njournal.retention_days = 36501",
            &[
                ("number.range", 2, "store.retention_days"),
                ("number.range", 3, "journal.retention_days"),
            ],
        ),
        case(
            1,
            "schema = 1\nstore.retention_days = 31\njournal.retention_days = 30",
            &[("retention.journal_shorter", 3, "journal.retention_days")],
        ),
        // Shorter than the default of the other one.
        case(
            1,
            "schema = 1\njournal.retention_days = 89",
            &[("retention.journal_shorter", 2, "journal.retention_days")],
        ),
        case(
            1,
            "schema = 1\nstore.retention_days = 366",
            &[
                ("retention.fingerprints_shorter", 2, "store.retention_days"),
                ("retention.journal_shorter", 2, "store.retention_days"),
            ],
        ),
        // As long is too short, and both defaults count too.
        case(
            1,
            "schema = 1\nstore.retention_days = 30\nstore.fingerprint_days = 30",
            &[(
                "retention.fingerprints_shorter",
                3,
                "store.fingerprint_days",
            )],
        ),
        case(
            1,
            "schema = 1\nstore.purge = true\nstore.fingerprint_days = 90",
            &[(
                "retention.fingerprints_shorter",
                3,
                "store.fingerprint_days",
            )],
        ),
        case(
            1,
            "schema = 1\nstore.retention_days = 365",
            &[("retention.fingerprints_shorter", 2, "store.retention_days")],
        ),
        case(
            1,
            "schema = 1\nstore.purge = \"yes\"\njournal.days = 30",
            &[
                ("value.type", 2, "store.purge"),
                ("key.unknown", 3, "journal.days"),
            ],
        ),
        case(
            1,
            "schema = 1\nsnapshot.at = \"24:00\"",
            &[("time.invalid", 2, "snapshot.at")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nfile_mode = \"0464\"",
            &[("file_mode.invalid", 5, "destination[0].file_mode")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nconsumer = \"takes\"\nexpect_taken_within = 60",
            &[(
                "expect_taken_within.needs_marker",
                6,
                "destination[0].expect_taken_within",
            )],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nconsumer = \"takes\"\nexpect_taken_within = 60\nmarker = \"..\"",
            &[("marker.invalid", 7, "destination[0].marker")],
        ),
        case(
            11,
            "queue = \"missing\"",
            &[("ref.queue", 11, "input[0].queue")],
        ),
        case(
            14,
            "queue = \"missing\"",
            &[("ref.queue", 14, "entry[0].queue")],
        ),
        case(
            18,
            "  { copy = \"missing\" },",
            &[("ref.destination", 18, "entry[0].route[0].copy")],
        ),
        case(
            10,
            "path = \"nas/scans\"",
            &[("path.not_absolute", 10, "input[0].path")],
        ),
        case(
            4,
            "path = \"archive\"",
            &[("path.not_absolute", 4, "destination[0].path")],
        ),
        case(
            10,
            "path = \"/nas/../scans\"",
            &[("path.not_normal", 10, "input[0].path")],
        ),
        case(
            10,
            "path = \"/nas/scans/\"",
            &[("path.not_normal", 10, "input[0].path")],
        ),
        case(
            10,
            "path = \"/\"",
            &[("path.not_normal", 10, "input[0].path")],
        ),
        case(
            10,
            "path = \"/data\"",
            &[("path.inside_data", 10, "input[0].path")],
        ),
        case(
            4,
            "path = \"/data/documents\"",
            &[("path.inside_data", 4, "destination[0].path")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\n[[destination]]\nid = \"twin\"\npath = \"/nas/archive\"",
            &[("path.duplicate", 7, "destination[1].path")],
        ),
        // Both rules of AD-24 name two inputs on one folder.
        case(
            21,
            "[[input]]\nid = \"twin\"\npath = \"/nas/scans\"\nqueue = \"inbox\"",
            &[
                ("path.duplicate", 23, "input[1].path"),
                ("path.input_overlap", 23, "input[1].path"),
            ],
        ),
        case(
            21,
            "[[input]]\nid = \"inner\"\npath = \"/nas/scans/inner\"\nqueue = \"inbox\"",
            &[("path.input_overlap", 23, "input[1].path")],
        ),
        case(
            21,
            "[[input]]\nid = \"outer\"\npath = \"/nas\"\nqueue = \"inbox\"",
            &[
                ("path.loop", 4, "destination[0].path"),
                ("path.input_overlap", 10, "input[0].path"),
            ],
        ),
        case(
            4,
            "path = \"/nas/scans\"",
            &[("path.loop", 4, "destination[0].path")],
        ),
        case(
            4,
            "path = \"/nas/scans/out\"",
            &[("path.loop", 4, "destination[0].path")],
        ),
        case(
            4,
            "path = \"/nas\"",
            &[("path.loop", 4, "destination[0].path")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nstaging = \"/nas/scans/staging\"",
            &[("path.loop", 5, "destination[0].staging")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nstaging = \"/nas/archive/staging\"\nwatches_subfolders = true",
            &[(
                "staging.inside_watched_destination",
                5,
                "destination[0].staging",
            )],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nmarker = \"../marker\"",
            &[("marker.invalid", 5, "destination[0].marker")],
        ),
        case(
            4,
            "path = \"/nas/archive\"\nmarker = \"/marker\"",
            &[("marker.invalid", 5, "destination[0].marker")],
        ),
        case(
            11,
            "queue = \"inbox\"\nignore = [\"*.tmp\",\n\"[\"]",
            &[("glob.invalid", 13, "input[0].ignore[1]")],
        ),
        case(
            18,
            "  { },\n  { copy = \"archive\" },",
            &[("route.action", 18, "entry[0].route[0]")],
        ),
        case(
            18,
            "  { copy = \"archive\", release = true },",
            &[
                ("route.action", 18, "entry[0].route[0]"),
                ("route.release_position", 18, "entry[0].route[0].release"),
                ("route.release_position", 19, "entry[0].route[1].release"),
            ],
        ),
        case(18, "", &[("route.no_copy", 17, "entry[0].route")]),
        case(
            18,
            "  { copy = \"archive\" },\n  { copy = \"archive\" },",
            &[("route.copy_repeated", 19, "entry[0].route[1].copy")],
        ),
        case(19, "", &[("route.release_missing", 17, "entry[0].route")]),
        case(
            18,
            "  { release = true },\n  { copy = \"archive\" },",
            &[
                ("route.release_position", 18, "entry[0].route[0].release"),
                ("route.release_position", 20, "entry[0].route[2].release"),
            ],
        ),
        case(
            19,
            "  { release = false },",
            &[("release.value", 19, "entry[0].route[1].release")],
        ),
        // An entry follows a route or opens another queue: one of them.
        case(
            16,
            "description = \"Copies to the archive\"\nopens = \"inbox\"",
            &[
                ("entry.both", 17, "entry[0].opens"),
                ("entry.opens_own_queue", 17, "entry[0].opens"),
            ],
        ),
        case(
            20,
            "]\n[[entry]]\nid = \"none\"\nqueue = \"inbox\"\nlabel = \"None\"\ndescription = \"Does nothing\"",
            &[("entry.neither", 21, "entry[1].route")],
        ),
        case(
            20,
            "]\n[[entry]]\nid = \"mail\"\nqueue = \"inbox\"\nlabel = \"Mail\"\ndescription = \"Opens the mail\"\nopens = \"mail\"",
            &[("ref.queue", 26, "entry[1].opens")],
        ),
        case(
            20,
            "]\n[[entry]]\nid = \"mail\"\nqueue = \"inbox\"\nlabel = \"Mail\"\ndescription = \"Opens the mail\"\nopens = \"\"",
            &[("text.empty", 26, "entry[1].opens")],
        ),
        // ---- the emails ----
        case(
            1,
            "schema = 1\naddress = \"ftp://pointsman.example.org\"",
            &[("address.invalid", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"pointsman.example.org\"",
            &[("address.invalid", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"https://\"",
            &[("address.invalid", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"https://pointsman.example.org/?page=1\"",
            &[("address.invalid", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"https://pointsman.example.org/a b\"",
            &[("address.invalid", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"https://someone:secret@pointsman.example.org\"",
            &[("address.credentials", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"someone@pointsman.example.org\"",
            &[("address.credentials", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"https:/someone:secret@pointsman.example.org\"",
            &[("address.credentials", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = \"\"",
            &[("text.empty", 2, "address")],
        ),
        case(
            1,
            "schema = 1\naddress = 8080",
            &[("value.type", 2, "address")],
        ),
        case(
            1,
            "schema = 1\nsmtp = \"mail\"",
            &[("value.type", 2, "smtp")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"",
            &[
                ("key.missing", 2, "smtp.recipient"),
                ("key.missing", 2, "smtp.sender"),
            ],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"",
            &[("key.missing", 2, "smtp.host")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nhost = \"mail.example.org:587\"",
            &[("host.invalid", 5, "smtp.host")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nhost = \"smtp://mail.example.org\"",
            &[("host.invalid", 5, "smtp.host")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nhost = \"\"",
            &[("text.empty", 5, "smtp.host")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nrecipient = \"admin@example.org\"\nsender = \"Pointsman <pointsman@example.org>\"",
            &[("email.invalid", 5, "smtp.sender")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org, other@example.org\"",
            &[("email.invalid", 5, "smtp.recipient")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nport = 0",
            &[("number.range", 6, "smtp.port")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nsecurity = \"none\"",
            &[("value.allowed", 6, "smtp.security")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\nuser = \"\"",
            &[("text.empty", 6, "smtp.user")],
        ),
        case(
            1,
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\npassword = \"secret\"",
            &[("key.unknown", 6, "smtp.password")],
        ),
        case(
            1,
            "schema = 1\n[alerts]\nkinds = [\"snapshot_failed\", \"all\", 3]",
            &[
                ("value.allowed", 3, "alerts.kinds[1]"),
                ("value.type", 3, "alerts.kinds[2]"),
            ],
        ),
        case(
            1,
            "schema = 1\n[alerts]\nkinds = \"snapshot_failed\"",
            &[("value.type", 3, "alerts.kinds")],
        ),
        case(
            1,
            "schema = 1\n[alerts]\nlanguage = \"de\"",
            &[("value.allowed", 3, "alerts.language")],
        ),
        case(
            1,
            "schema = 1\n[alerts]\ndigest = true",
            &[("key.unknown", 3, "alerts.digest")],
        ),
        // A malformed step or table does not shift the place of the next ones.
        case(
            18,
            "  5,\n  { copy = \"missing\" },",
            &[
                ("route.action", 18, "entry[0].route[0]"),
                ("ref.destination", 19, "entry[0].route[1].copy"),
            ],
        ),
    ]
}

#[test]
fn every_broken_rule_is_reported_with_its_line_and_key_path() {
    assert!(parse(VALID).unwrap().warnings.is_empty());
    for Case(line, replacement, expected) in error_cases() {
        let findings = parse(&with_line(line, &replacement)).expect_err(&replacement);
        assert_eq!(summary(&findings), expected, "{replacement}");
        for finding in findings {
            assert_eq!(finding.code.severity(), Severity::Error);
        }
    }
}

#[test]
fn every_error_of_a_file_is_reported_in_the_order_of_the_lines() {
    let findings = parse(
        r#"schema = 1
[[input]]
id = "scans"
path = "/nas/scans"
queue = "none"
[[destination]]
id = "out"
path = "/nas/scans/out"
[[destination]]
id = "out"
path = "relative"
allow_delete = true
"#,
    )
    .unwrap_err();
    assert_eq!(
        summary(&findings),
        [
            ("ref.queue", 5, "input[0].queue"),
            ("path.loop", 8, "destination[0].path"),
            ("id.duplicate", 10, "destination[1].id"),
            ("path.not_absolute", 11, "destination[1].path"),
        ],
        "errors only"
    );
}

#[test]
fn a_value_of_the_wrong_type_keeps_the_place_of_the_next_objects() {
    let findings = parse("schema = 1\nqueue = [\n5,\n{ id = \"A\", label = \"a\" }]").unwrap_err();
    assert_eq!(
        summary(&findings),
        [
            ("value.type", 3, "queue[0]"),
            ("id.invalid", 4, "queue[1].id")
        ]
    );
}

#[test]
fn every_syntax_error_is_located() {
    let findings = parse("schema = 1\r\n[[queue]]\r\nid = inbox\r\nlabel = \r\n").unwrap_err();
    let lines: Vec<_> = findings.iter().map(|finding| finding.line).collect();
    assert_eq!(lines, [Some(3), Some(4)]);
    assert!(
        findings
            .iter()
            .all(|finding| finding.code == Code::TomlSyntax)
    );
    assert!(findings[0].args[0].1.contains("(column 6)"), "{findings:?}");
}

#[test]
fn a_text_that_is_not_utf8_is_located() {
    let finding = decode(b"schema = 1\n# caf\xe9\n").unwrap_err();
    assert_eq!((finding.code, finding.line), (Code::TomlNotUtf8, Some(2)));
    assert_eq!(decode("# café".as_bytes()), Ok("# café"));
}

#[test]
fn risky_settings_are_warned_about_and_accepted() {
    for (settings, expected) in [
        (
            "staging = \"/nas/archive/staging\"",
            ("staging.inside_destination", 5, "destination[0].staging"),
        ),
        (
            "staging = \"/nas/archive\"",
            ("staging.inside_destination", 5, "destination[0].staging"),
        ),
        (
            "allow_delete = true",
            ("allow_delete.not_takes", 5, "destination[0].allow_delete"),
        ),
        (
            "allow_delete = true\nconsumer = \"keeps\"",
            ("allow_delete.not_takes", 5, "destination[0].allow_delete"),
        ),
        (
            "expect_taken_within = 60",
            (
                "expect_taken_within.not_takes",
                5,
                "destination[0].expect_taken_within",
            ),
        ),
        (
            "expect_taken_within = 60\nconsumer = \"keeps\"",
            (
                "expect_taken_within.not_takes",
                5,
                "destination[0].expect_taken_within",
            ),
        ),
    ] {
        let text = with_line(4, &format!("path = \"/nas/archive\"\n{settings}"));
        let checked = parse(&text).unwrap();
        assert_eq!(summary(&checked.warnings), [expected], "{settings}");
        assert_eq!(checked.warnings[0].code.severity(), Severity::Warning);
    }
    let takes = "path = \"/nas/archive\"\nallow_delete = true\nconsumer = \"takes\"\nexpect_taken_within = 60\nmarker = \".mounted\"";
    assert!(parse(&with_line(4, takes)).unwrap().warnings.is_empty());
}

#[test]
fn limits_are_inclusive_and_similar_names_are_not_nested() {
    for (line, replacement) in [
        (4, "path = \"/nas/scans-done\"".to_owned()),
        (4, "path = \"/database\"".to_owned()),
        (15, format!("label = \"{}\"", "é".repeat(80))),
        (16, format!("description = \"{}\"", "é".repeat(200))),
        (9, format!("id = \"{}\"", "a".repeat(48))),
        (
            11,
            "queue = \"inbox\"\nscan_interval = 2\nquiet_period = 86_400".to_owned(),
        ),
        (
            4,
            "path = \"/nas/archive\"\nfile_mode = \"600\"\nfile_group = 4294967294".to_owned(),
        ),
    ] {
        let result = parse(&with_line(line, &replacement));
        assert!(result.is_ok(), "{replacement}: {result:?}");
    }
}

#[test]
fn a_subfolder_is_the_name_of_one_folder() {
    let with = |name: &str| {
        let line = format!("path = \"/nas/archive\"\nchoose_folder = true\nsubfolder = \"{name}\"");
        parse(&with_line(4, &line))
    };
    let longest = "a".repeat(255);
    for name in ["incoming", "Élan 2", "a b", "a..b", "@x", longest.as_str()] {
        let config = with(name).unwrap().config;
        assert_eq!(config.destinations[0].subfolder.as_deref(), Some(name));
    }
    for name in [
        "",
        "a/b",
        "/a",
        "a/",
        ".",
        "..",
        ".x",
        "../a",
        "a\\u0000b",
        "a\\nb",
    ] {
        let found = with(name).unwrap_err();
        let expected = [("subfolder.invalid", 6, "destination[0].subfolder")];
        assert_eq!(summary(&found), expected, "{name}");
    }
    assert!(with(&"é".repeat(128)).is_err());
}

#[test]
fn a_route_asks_for_one_folder_only() {
    let with = |choose: bool| {
        let other = format!(
            "path = \"/nas/archive\"\nchoose_folder = {choose}\n[[destination]]\nid = \"other\"\n\
             path = \"/nas/other\"\nchoose_folder = true"
        );
        let text = with_line(18, "  { copy = \"archive\" },\n  { copy = \"other\" },");
        parse(&text.replace("path = \"/nas/archive\"", &other))
    };
    assert!(with(false).is_ok());
    let found = with(true).unwrap_err();
    let expected = [("route.choose_folder_repeated", 24, "entry[0].route[1].copy")];
    assert_eq!(summary(&found), expected);
    for language in [Language::English, Language::French] {
        let text = language.text_with(&found[0].message_key(), found[0].message_args());
        assert!(text.contains("archive") && text.contains("other"), "{text}");
    }
}

/// One file must never be the copy of two places.
#[test]
fn nothing_else_goes_where_a_person_chooses_a_folder() {
    let overlap = "path.choose_folder_overlap";
    let choosing = "\nchoose_folder = true";
    let found = |first: &str, second: &str| -> Vec<(String, String)> {
        let text = format!(
            "schema = 1\n[[destination]]\nid = \"first\"\n{first}\n\
             [[destination]]\nid = \"second\"\n{second}\n"
        );
        match parse(&text) {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .into_iter()
                .inspect(|error| {
                    for language in [Language::English, Language::French] {
                        let text = language.text_with(&error.message_key(), error.message_args());
                        assert!(text.contains("second") || text.contains("first"), "{text}");
                        assert!(text.contains("/nas"), "{text}");
                    }
                })
                .map(|error| (error.code.as_str().to_owned(), error.path))
                .collect(),
        }
    };
    let projects = format!("path = \"/nas/projects\"{choosing}");
    let error = |code: &str, path: &str| vec![(code.to_owned(), path.to_owned())];
    for (second, expected) in [
        (
            "path = \"/nas/projects/a\"",
            error(overlap, "destination[1].path"),
        ),
        (
            "path = \"/nas/projects/a/b\"",
            error(overlap, "destination[1].path"),
        ),
        ("path = \"/nas\"", error(overlap, "destination[0].path")),
        (
            "path = \"/nas/projects\"",
            error("path.duplicate", "destination[1].path"),
        ),
        ("path = \"/nas/projects-2\"", vec![]),
        (
            "path = \"/nas/b\"\nstaging = \"/nas/projects/work\"",
            error(overlap, "destination[1].staging"),
        ),
        (
            "path = \"/nas/b\"\nstaging = \"/nas/projects\"",
            error(overlap, "destination[1].staging"),
        ),
        (
            "path = \"/data-2/b\"\nstaging = \"/nas\"",
            error(overlap, "destination[1].staging"),
        ),
        ("path = \"/nas/b\"\nstaging = \"/nas/work\"", vec![]),
    ] {
        assert_eq!(found(&projects, second), expected, "{second}");
        // Also when a person chooses a folder in both.
        let both = second.replacen('\n', &format!("{choosing}\n"), 1);
        assert_eq!(found(&projects, &both), expected, "{both}");
    }
    // Where nobody chooses, one may be in the other, as before.
    let plain = "path = \"/nas/projects\"";
    assert_eq!(found(plain, "path = \"/nas/projects/a\""), []);
    // Its own staging folder may be there.
    let own = format!("{projects}\nstaging = \"/nas/projects/work\"");
    assert_eq!(found(&own, "path = \"/nas/b\""), []);
}

#[test]
fn the_number_of_errors_is_bounded_and_warnings_never_hide_one() {
    let mut text = String::from("schema = 1\n");
    for index in 0..1200 {
        text += &format!(
            "[[destination]]\nid = \"d{index}\"\npath = \"/nas/{index}\"\nallow_delete = true\n"
        );
    }
    assert_eq!(parse(&text).unwrap().warnings.len(), 1200);
    assert_eq!(parse(&format!("{text}oops = 1\n")).unwrap_err().len(), 1);
    let many: String = (0..1200)
        .map(|index| format!("oops{index} = 1\n"))
        .collect();
    assert_eq!(parse(&(text + &many)).unwrap_err().len(), 1000);
}

#[test]
fn the_canonical_text_of_the_smallest_configuration_holds_the_defaults() {
    let config = parse("schema = 1").unwrap().config;
    assert_eq!(
        to_canonical_toml(&config),
        "schema = 1\n\n[store]\nmin_free_mb = 1024\npurge = false\nretention_days = 90\n\
         fingerprint_days = 365\n\n[snapshot]\nenabled = true\nat = \"02:30\"\n\n\
         [journal]\nretention_days = 365\n"
    );
}

/// A configuration written before the emails existed stays valid and keeps its text; the
/// mail server and what differs from the defaults are written, in one fixed form.
#[test]
fn the_mail_settings_are_written_only_when_they_are_set() {
    let plain = parse(VALID).unwrap().config;
    assert_eq!(plain.address, None);
    assert_eq!(plain.smtp, None);
    assert_eq!(plain.alerts, AlertSettings::default());
    assert_eq!(
        plain.alerts.kinds,
        [
            "route_not_completed",
            "undo_incomplete",
            "snapshot_failed",
            "copy_not_taken"
        ]
    );
    assert_eq!(plain.alerts.language, Language::English);
    let text = to_canonical_toml(&plain);
    for absent in ["address", "smtp", "alerts"] {
        assert!(!text.contains(absent), "{absent}");
    }
    // The defaults, written out, are not written again.
    let written = format!(
        "{VALID}[alerts]\nlanguage = \"en\"\nkinds = [\"copy_not_taken\", \"snapshot_failed\", \
         \"undo_incomplete\", \"route_not_completed\", \"snapshot_failed\"]\n"
    );
    assert_eq!(to_canonical_toml(&parse(&written).unwrap().config), text);

    let full = with_line(
        1,
        "schema = 1\naddress = \" https://pointsman.example.org:8443/pointsman \"\n\
         [alerts]\nlanguage = \"fr\"\nkinds = [\"purge_failed\", \"route_not_completed\"]\n\
         [smtp]\nrecipient = \" admin@example.org \"\nsender = \"pointsman@example.org\"\n\
         host = \" mail.example.org \"",
    );
    let config = parse(&full).unwrap().config;
    assert_eq!(
        config.address.as_deref(),
        Some("https://pointsman.example.org:8443/pointsman")
    );
    assert_eq!(config.alerts.kinds, ["route_not_completed", "purge_failed"]);
    assert!(config.alerts.sends("purge_failed") && !config.alerts.sends("snapshot_failed"));
    assert_eq!(config.alerts.language, Language::French);
    let smtp = config.smtp.clone().unwrap();
    assert_eq!((smtp.host.as_str(), smtp.port), ("mail.example.org", 587));
    assert_eq!(smtp.security, Security::Starttls);
    assert_eq!(smtp.user, None);
    assert_eq!(smtp.recipient, "admin@example.org");
    let canonical = to_canonical_toml(&config);
    assert!(
        canonical.starts_with(
            "schema = 1\naddress = \"https://pointsman.example.org:8443/pointsman\"\n\n[store]\n"
        ),
        "{canonical}"
    );
    assert!(
        canonical.contains(
            "\n[journal]\nretention_days = 365\n\n[smtp]\nhost = \"mail.example.org\"\n\
             port = 587\nsecurity = \"starttls\"\nsender = \"pointsman@example.org\"\n\
             recipient = \"admin@example.org\"\n\n[alerts]\n\
             kinds = [\"route_not_completed\", \"purge_failed\"]\nlanguage = \"fr\"\n\n\
             [[destination]]\n"
        ),
        "{canonical}"
    );
    assert_eq!(parse(&canonical).unwrap().config, config);

    // No kind at all is a choice, and stays one.
    let none = parse("schema = 1\nalerts.kinds = []").unwrap().config;
    assert!(none.alerts.kinds.is_empty());
    let canonical = to_canonical_toml(&none);
    assert!(canonical.ends_with("\n[alerts]\nkinds = []\nlanguage = \"en\"\n"));
    assert_eq!(parse(&canonical).unwrap().config, none);

    for (text, user, security, port) in [
        (
            "user = \" mailer \"\nsecurity = \"tls\"\nport = 465",
            Some("mailer"),
            Security::Tls,
            465,
        ),
        ("host = \"2001:db8::25\"", None, Security::Starttls, 587),
        (
            "host = \"192.0.2.25\"\nport = 65535",
            None,
            Security::Starttls,
            65535,
        ),
    ] {
        let text = format!(
            "schema = 1\n[smtp]\nhost = \"mail.example.org\"\nsender = \"a@example.org\"\n\
             recipient = \"b@example.org\"\n{text}"
        );
        // The later key of a pair wins nowhere: a host given twice is a syntax error.
        let text = match text.matches("host =").count() {
            2 => text.replacen("host = \"mail.example.org\"\n", "", 1),
            _ => text,
        };
        let smtp = parse(&text).unwrap().config.smtp.unwrap();
        assert_eq!(smtp.user.as_deref(), user, "{text}");
        assert_eq!((smtp.security, smtp.port), (security, port), "{text}");
    }
    for address in [
        "http://nas.example.org:8080",
        "https://pointsman.example.org/",
        "HTTPS://Pointsman.Example.Org",
        "http://[2001:db8::1]:8080/pointsman",
    ] {
        let text = format!("schema = 1\naddress = \"{address}\"");
        assert_eq!(
            parse(&text).unwrap().config.address.as_deref(),
            Some(address)
        );
    }
}

/// The arrival email is on with a pause of one hour unless the configuration says otherwise,
/// and a configuration written before these two keys keeps its text.
#[test]
fn the_arrival_email_and_its_pause_are_written_only_when_they_are_set() {
    let plain = parse(VALID).unwrap().config;
    assert!(plain.alerts.arrival);
    assert_eq!(plain.alerts.arrival_pause, 60);
    // Written out, the defaults are not written again.
    let written = format!("{VALID}[alerts]\narrival = true\narrival_pause = 60\n");
    let written = parse(&written).unwrap().config;
    assert_eq!(written, plain);
    assert!(!to_canonical_toml(&written).contains("alerts"));

    // A table of the alerts written before the two keys existed keeps its text.
    let earlier = "schema = 1\n[alerts]\nkinds = []\n";
    let config = parse(earlier).unwrap().config;
    assert!(config.alerts.arrival);
    let canonical = to_canonical_toml(&config);
    assert!(canonical.ends_with("\n[alerts]\nkinds = []\nlanguage = \"en\"\n"));

    for (text, arrival, pause, end) in [
        (
            "arrival = false",
            false,
            60,
            "language = \"en\"\narrival = false\n",
        ),
        (
            "arrival_pause = 1",
            true,
            1,
            "language = \"en\"\narrival_pause = 1\n",
        ),
        (
            "arrival_pause = 10080\narrival = false",
            false,
            10_080,
            "language = \"en\"\narrival = false\narrival_pause = 10080\n",
        ),
    ] {
        let config = parse(&format!("schema = 1\n[alerts]\n{text}"))
            .unwrap()
            .config;
        assert_eq!(config.alerts.arrival, arrival, "{text}");
        assert_eq!(config.alerts.arrival_pause, pause, "{text}");
        // The kinds and the language stay the default ones.
        assert_eq!(config.alerts.kinds, AlertSettings::default().kinds);
        let canonical = to_canonical_toml(&config);
        assert!(canonical.ends_with(end), "{canonical}");
        assert_eq!(parse(&canonical).unwrap().config, config);
    }

    for (text, code) in [
        ("arrival_pause = 0", Code::NumberRange),
        ("arrival_pause = 10081", Code::NumberRange),
        ("arrival_pause = -5", Code::NumberRange),
        ("arrival_pause = \"60\"", Code::ValueType),
        ("arrival_pause = 1.5", Code::ValueType),
        ("arrival = \"yes\"", Code::ValueType),
        ("arrival = 1", Code::ValueType),
    ] {
        let findings = parse(&format!("schema = 1\n[alerts]\n{text}")).unwrap_err();
        let key = text.split(' ').next().unwrap();
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].code, code, "{text}");
        assert_eq!(findings[0].path, format!("alerts.{key}"), "{text}");
        assert_eq!(findings[0].line, Some(3), "{text}");
        // The message exists in both languages, and names the bounds of the pause.
        for language in [Language::English, Language::French] {
            let found = &findings[0];
            let message = language.text_with(&found.message_key(), found.message_args());
            assert!(!message.contains("Unknown localization"), "{message}");
            if code == Code::NumberRange {
                assert!(message.contains("10080"), "{message}");
            }
        }
    }
}

/// The store names the kinds of incident; the configuration must know each of them.
#[test]
fn every_kind_of_incident_can_send_an_email() {
    let mut known: Vec<&str> = crate::store::IncidentKind::ALL
        .iter()
        .map(|kind| kind.as_str())
        .collect();
    let mut listed = INCIDENT_KINDS.to_vec();
    known.sort_unstable();
    listed.sort_unstable();
    assert_eq!(listed, known);
}

#[test]
fn the_canonical_text_gives_the_same_configuration_again() {
    let full = r#"schema = 1
[store]
min_free_mb = 2048
purge = true
retention_days = 7
fingerprint_days = 36500
[journal]
retention_days = 7
[snapshot]
enabled = false
at = "23:59"
[[entry]]
id = "e"
queue = "q"
label = "  Quotes \" and \\ and é 日本  "
description = 'C:\new'
route = [{ copy = "d" }, { release = true }]
[[queue]]
id = "q"
label = "Q"
[[input]]
id = "i"
label = "Input"
path = "/nas/in\u0007\u007f\"put"
queue = "q"
scan_interval = 0x20
quiet_period = 5
check_complete = false
reappear_days = 0
ignore = ["*.tmp", 'a\*', "{x,y}"]
[[destination]]
id = "d"
label = "D"
path = "/nas/out"
choose_folder = true
subfolder = "new files"
exclude = ["@eaDir", 'a\*', "{x,y}"]
consumer = "takes"
allow_delete = true
on_name_taken = "refuse"
marker = ".mounted"
marker_in_parent = true
staging = "/nas/staging"
watches_subfolders = true
file_mode = "0664"
file_group = 100
copy_timeout = 3600
expect_taken_within = 43200
"#;
    for text in [full, VALID] {
        let config = parse(text).unwrap().config;
        let canonical = to_canonical_toml(&config);
        let again = parse(&canonical).unwrap().config;
        assert_eq!(again, config, "{canonical}");
        assert_eq!(to_canonical_toml(&again), canonical);
        // What a browser sends back for a hidden field.
        let posted = canonical.replace('\n', "\r\n");
        assert_eq!(parse(&posted).unwrap().config, config);
    }
    assert_eq!(
        parse(full).unwrap().config.entries[0].label,
        "Quotes \" and \\ and é 日本"
    );
}

#[test]
fn the_example_imports_without_finding_and_is_in_canonical_form() {
    let example = include_str!("../../examples/pointsman.toml");
    let checked = parse(example).unwrap();
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    assert_eq!(to_canonical_toml(&checked.config), example);
}

#[test]
fn quoted_text_is_short_and_has_no_control_character() {
    assert_eq!(quote("a\u{1b}[31m\nb"), "a\u{fffd}[31m\u{fffd}b");
    assert_eq!(quote(&"é".repeat(200)), "é".repeat(200));
    assert_eq!(quote(&"é".repeat(201)), format!("{}…", "é".repeat(200)));
}

// ---- the contract ----

/// Code and English text of each finding of `contract.yaml`.
fn contract_messages() -> Vec<(String, String)> {
    let contract = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "_bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml",
    );
    let contract = fs::read_to_string(contract).unwrap();
    let (_, validation) = contract.split_once("\nvalidation:\n").unwrap();
    let (_, messages) = validation.split_once("\n  errors:\n").unwrap();
    let (messages, _) = messages.split_once("\n  purge_confirmation").unwrap();
    messages
        .lines()
        .filter_map(|line| {
            let (code, rest) = line.trim().split_once(':')?;
            let (text, _) = rest.trim().strip_prefix('"')?.split_once('"')?;
            Some((code.to_owned(), text.to_owned()))
        })
        .collect()
}

#[test]
fn the_codes_and_english_messages_are_those_of_the_contract() {
    let contract = contract_messages();
    let expected: HashSet<&str> = contract.iter().map(|(code, _)| code.as_str()).collect();
    let codes: HashSet<&str> = Code::ALL.iter().map(|code| code.as_str()).collect();
    assert_eq!(codes, expected);

    for (code, text) in &contract {
        // Each argument stands for itself: `{path}` gives `{path}`.
        let names: Vec<&str> = text
            .split('{')
            .skip(1)
            .filter_map(|part| part.split('}').next())
            .collect();
        let args: Vec<(&'static str, String)> = names
            .iter()
            .map(|name| (&*name.to_string().leak(), format!("{{{name}}}")))
            .collect();
        let code = Code::ALL
            .iter()
            .find(|known| known.as_str() == code)
            .unwrap();
        let key = Finding::new(*code, "", None, &[]).message_key();
        assert_eq!(&Language::English.text_with(&key, args.clone()), text);
        let french = Language::French.text_with(&key, args);
        assert!(
            !french.contains("Unknown localization") && !french.contains("{$"),
            "{french}"
        );
        assert_ne!(&french, text);
        // What is wrong, then what to do.
        for text in [text, &french] {
            // A path in the statement may hold ". " too; a sentence starts with a capital.
            let mut sentences = text.split(". ").skip(1);
            let has_next = sentences.any(|it| it.starts_with(char::is_uppercase));
            assert!(has_next, "no next step: {text}");
        }
    }
}

/// An address that holds a password is refused without being repeated.
#[test]
fn a_secret_in_the_address_is_not_quoted() {
    let text = "schema = 1\naddress = \"https://someone:hunter2@pointsman.example.org\"";
    let findings = parse(text).unwrap_err();
    assert_eq!(findings.len(), 1);
    assert!(findings[0].args.is_empty(), "{findings:?}");
    for language in [Language::English, Language::French] {
        let message = language.text_with(&findings[0].message_key(), findings[0].message_args());
        assert!(!message.contains("hunter2") && !message.contains("someone"));
    }
}

/// The arguments a finding really carries fill its message in both languages.
#[test]
fn every_reported_error_has_a_complete_message() {
    let mut seen = HashSet::new();
    for Case(line, replacement, _) in error_cases() {
        for finding in parse(&with_line(line, &replacement)).unwrap_err() {
            for language in [Language::English, Language::French] {
                let text = language.text_with(&finding.message_key(), finding.message_args());
                assert!(!text.contains("{$"), "{text}");
            }
            seen.insert(finding.code.as_str());
        }
    }
    // Covered by their own tests: no line of `VALID` can give them.
    seen.extend([
        "toml.syntax",
        "toml.not_utf8",
        "revision.stale",
        "state.in_use",
        "subfolder.invalid",
        "route.choose_folder_repeated",
        "path.choose_folder_overlap",
    ]);
    let missing: Vec<_> = Code::ALL
        .iter()
        .filter(|code| code.severity() == Severity::Error && !seen.contains(code.as_str()))
        .collect();
    assert!(missing.is_empty(), "no case for {missing:?}");
}

#[test]
fn a_purge_that_starts_or_takes_more_is_told_from_one_that_does_not() {
    let retention = |purge: bool, originals: i64, fingerprints: i64, journal: i64| {
        let text = format!(
            "schema = 1\nstore.purge = {purge}\nstore.retention_days = {originals}\n\
             store.fingerprint_days = {fingerprints}\njournal.retention_days = {journal}"
        );
        parse(&text).unwrap().config.retention()
    };
    let on = retention(true, 30, 40, 31);
    let is_shorter = |new: Option<Retention>, former| new.unwrap().is_shorter(former);
    assert_eq!(retention(false, 7, 8, 7), None);
    assert!(is_shorter(on, None));
    assert!(!is_shorter(on, on));
    assert!(!is_shorter(retention(true, 31, 40, 31), on));
    assert!(is_shorter(retention(true, 29, 400, 400), on));
    assert!(is_shorter(retention(true, 31, 39, 400), on));
    assert!(is_shorter(on, retention(true, 30, 40, 32)));
}

/// The digest leaves on Monday and Thursday at 07:00 unless the configuration says otherwise,
/// and a configuration written before these two keys keeps its text.
#[test]
fn the_days_and_the_time_of_the_digest_are_written_only_when_they_are_set() {
    use jiff::civil::Weekday;

    let plain = parse(VALID).unwrap().config;
    assert_eq!(
        plain.alerts.digest_days,
        [Weekday::Monday, Weekday::Thursday]
    );
    assert_eq!(plain.alerts.digest_at, "07:00");
    // Written out, in any order and twice, the defaults are not written again.
    let written = format!(
        "{VALID}[alerts]\ndigest_days = [\"thu\", \"mon\", \"thu\"]\ndigest_at = \"07:00\"\n"
    );
    let written = parse(&written).unwrap().config;
    assert_eq!(written, plain);
    assert!(!to_canonical_toml(&written).contains("alerts"));

    // A table of the alerts written before the two keys existed keeps its text.
    let earlier = "schema = 1\n[alerts]\nkinds = []\narrival = false\n";
    let config = parse(earlier).unwrap().config;
    let canonical = to_canonical_toml(&config);
    assert!(canonical.ends_with("\n[alerts]\nkinds = []\nlanguage = \"en\"\narrival = false\n"));

    for (text, days, at, end) in [
        (
            "digest_days = []",
            vec![],
            "07:00",
            "language = \"en\"\ndigest_days = []\n",
        ),
        (
            "digest_days = [\"sun\", \"mon\", \"sat\"]",
            vec![Weekday::Monday, Weekday::Saturday, Weekday::Sunday],
            "07:00",
            "language = \"en\"\ndigest_days = [\"mon\", \"sat\", \"sun\"]\n",
        ),
        (
            "digest_at = \"23:59\"",
            vec![Weekday::Monday, Weekday::Thursday],
            "23:59",
            "language = \"en\"\ndigest_at = \"23:59\"\n",
        ),
        (
            "digest_at = \"00:00\"\ndigest_days = [\"tue\", \"wed\", \"fri\"]\narrival_pause = 5",
            vec![Weekday::Tuesday, Weekday::Wednesday, Weekday::Friday],
            "00:00",
            "arrival_pause = 5\ndigest_days = [\"tue\", \"wed\", \"fri\"]\ndigest_at = \"00:00\"\n",
        ),
    ] {
        let config = parse(&format!("schema = 1\n[alerts]\n{text}"))
            .unwrap()
            .config;
        assert_eq!(config.alerts.digest_days, days, "{text}");
        assert_eq!(config.alerts.digest_at, at, "{text}");
        // The kinds and the language stay the default ones.
        assert_eq!(config.alerts.kinds, AlertSettings::default().kinds);
        let canonical = to_canonical_toml(&config);
        assert!(canonical.ends_with(end), "{canonical}");
        assert_eq!(parse(&canonical).unwrap().config, config);
    }

    for (text, code, path) in [
        (
            "digest_days = [\"monday\"]",
            Code::ValueAllowed,
            "digest_days[0]",
        ),
        (
            "digest_days = [\"mon\", \"Thu\"]",
            Code::ValueAllowed,
            "digest_days[1]",
        ),
        ("digest_days = [1]", Code::ValueType, "digest_days[0]"),
        ("digest_days = \"mon\"", Code::ValueType, "digest_days"),
        ("digest_at = \"7:00\"", Code::TimeInvalid, "digest_at"),
        ("digest_at = \"24:00\"", Code::TimeInvalid, "digest_at"),
        ("digest_at = \"07:60\"", Code::TimeInvalid, "digest_at"),
        ("digest_at = \"7 am\"", Code::TimeInvalid, "digest_at"),
        ("digest_at = 7", Code::ValueType, "digest_at"),
        ("digest_at = 07:00:00", Code::ValueType, "digest_at"),
    ] {
        let findings = parse(&format!("schema = 1\n[alerts]\n{text}")).unwrap_err();
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].code, code, "{text}");
        assert_eq!(findings[0].path, format!("alerts.{path}"), "{text}");
        assert_eq!(findings[0].line, Some(3), "{text}");
        // The message exists in both languages, and names the days that are allowed.
        for language in [Language::English, Language::French] {
            let found = &findings[0];
            let message = language.text_with(&found.message_key(), found.message_args());
            assert!(!message.contains("Unknown localization"), "{message}");
            assert!(
                !message.contains("{$") && !message.contains("{ $"),
                "{message}"
            );
            if code == Code::ValueAllowed {
                assert!(
                    message.contains("mon, tue, wed, thu, fri, sat, sun"),
                    "{message}"
                );
            }
        }
    }
}

/// The last moment up to now when a chosen day showed the time of the digest.
#[test]
fn the_last_digest_time_follows_the_days_the_time_and_the_clocks() {
    use jiff::tz::TimeZone;

    let zone = TimeZone::get("Europe/Zurich").unwrap();
    let last = |alerts: &str, now: &str| {
        let config = parse(&format!("schema = 1\n[alerts]\n{alerts}"))
            .unwrap()
            .config;
        let now: jiff::Timestamp = now.parse().unwrap();
        let last = config.alerts.last_digest(now, &zone);
        last.map(|time| time.to_string())
    };
    // 2026-12-21 is a Monday; Zurich is one hour ahead of UTC in winter.
    for (alerts, now, expected) in [
        ("", "2026-12-21T05:59:59Z", Some("2026-12-17T06:00:00Z")),
        ("", "2026-12-21T06:00:00Z", Some("2026-12-21T06:00:00Z")),
        ("", "2026-12-23T23:00:00Z", Some("2026-12-21T06:00:00Z")),
        ("", "2026-12-24T06:00:01Z", Some("2026-12-24T06:00:00Z")),
        // One day only: a week back when its time is still to come today.
        (
            "digest_days = [\"mon\"]\ndigest_at = \"12:00\"",
            "2026-12-21T10:59:00Z",
            Some("2026-12-14T11:00:00Z"),
        ),
        ("digest_days = []", "2026-12-21T10:59:00Z", None),
        // A time that the clocks skip counts as much later as they skip.
        (
            "digest_days = [\"sun\"]\ndigest_at = \"02:30\"",
            "2027-03-28T01:29:59Z",
            Some("2027-03-21T01:30:00Z"),
        ),
        (
            "digest_days = [\"sun\"]\ndigest_at = \"02:30\"",
            "2027-03-28T01:30:00Z",
            Some("2027-03-28T01:30:00Z"),
        ),
        // Of a time that they repeat, the first counts.
        (
            "digest_days = [\"sun\"]\ndigest_at = \"02:30\"",
            "2027-10-31T01:45:00Z",
            Some("2027-10-31T00:30:00Z"),
        ),
    ] {
        assert_eq!(last(alerts, now).as_deref(), expected, "{alerts} at {now}");
    }
}
