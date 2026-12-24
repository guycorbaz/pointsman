//! What the validation reports.

use crate::i18n::FluentValue;

/// Longest value quoted in a message, in characters.
const LONGEST_QUOTE: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// Declares the codes of `contract.yaml`, section `validation`.
macro_rules! codes {
    ($($variant:ident $severity:ident $text:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Code {
            $($variant,)*
        }

        impl Code {
            #[cfg(test)]
            pub const ALL: &[Self] = &[$(Self::$variant,)*];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)*
                }
            }

            pub fn severity(self) -> Severity {
                match self {
                    $(Self::$variant => Severity::$severity,)*
                }
            }
        }
    };
}

codes! {
    TomlSyntax Error "toml.syntax",
    TomlNotUtf8 Error "toml.not_utf8",
    SchemaMissing Error "schema.missing",
    SchemaUnsupported Error "schema.unsupported",
    KeyUnknown Error "key.unknown",
    KeyMissing Error "key.missing",
    ValueType Error "value.type",
    ValueAllowed Error "value.allowed",
    IdInvalid Error "id.invalid",
    IdDuplicate Error "id.duplicate",
    LabelDuplicate Error "label.duplicate",
    TextEmpty Error "text.empty",
    TextTooLong Error "text.too_long",
    TextMultiline Error "text.multiline",
    NumberRange Error "number.range",
    TimeInvalid Error "time.invalid",
    FileModeInvalid Error "file_mode.invalid",
    RefQueue Error "ref.queue",
    RefDestination Error "ref.destination",
    PathNotAbsolute Error "path.not_absolute",
    PathNotNormal Error "path.not_normal",
    PathInsideData Error "path.inside_data",
    PathDuplicate Error "path.duplicate",
    PathLoop Error "path.loop",
    PathInputOverlap Error "path.input_overlap",
    PathChooseFolderOverlap Error "path.choose_folder_overlap",
    SubfolderInvalid Error "subfolder.invalid",
    SubfolderNeedsChooseFolder Error "subfolder.needs_choose_folder",
    ExcludeNeedsChooseFolder Error "exclude.needs_choose_folder",
    StagingInsideWatchedDestination Error "staging.inside_watched_destination",
    MarkerInvalid Error "marker.invalid",
    ExpectTakenWithinNeedsMarker Error "expect_taken_within.needs_marker",
    RetentionFloor Error "retention.floor",
    RetentionFingerprintsShorter Error "retention.fingerprints_shorter",
    RetentionJournalShorter Error "retention.journal_shorter",
    GlobInvalid Error "glob.invalid",
    AddressInvalid Error "address.invalid",
    AddressCredentials Error "address.credentials",
    HostInvalid Error "host.invalid",
    EmailInvalid Error "email.invalid",
    EntryBoth Error "entry.both",
    EntryNeither Error "entry.neither",
    EntryOpensOwnQueue Error "entry.opens_own_queue",
    RouteAction Error "route.action",
    RouteNoCopy Error "route.no_copy",
    RouteCopyRepeated Error "route.copy_repeated",
    RouteChooseFolderRepeated Error "route.choose_folder_repeated",
    RouteReleaseMissing Error "route.release_missing",
    RouteReleasePosition Error "route.release_position",
    ReleaseValue Error "release.value",
    StateInUse Error "state.in_use",
    RevisionStale Error "revision.stale",
    PathMissingNow Warning "path.missing_now",
    PathChooseFolderOverlapNow Warning "path.choose_folder_overlap_now",
    StagingOtherMount Warning "staging.other_mount",
    StagingInsideDestination Warning "staging.inside_destination",
    AllowDeleteNotTakes Warning "allow_delete.not_takes",
    ExpectTakenWithinNotTakes Warning "expect_taken_within.not_takes",
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub code: Code,
    /// Place in the configuration, 0-based: `entry[2].route[1].copy`; empty for the whole file.
    pub path: String,
    /// 1-based line of the checked text.
    pub line: Option<usize>,
    /// Named values of the message.
    pub args: Vec<(&'static str, String)>,
}

impl Finding {
    pub fn new(code: Code, path: &str, line: Option<usize>, args: &[(&'static str, &str)]) -> Self {
        Self {
            code,
            path: quote(path),
            line,
            args: args
                .iter()
                .map(|(name, value)| (*name, quote(value)))
                .collect(),
        }
    }

    /// The values of the message; a count is a number, so that Fluent picks the plural.
    pub fn message_args(&self) -> impl Iterator<Item = (&'static str, FluentValue<'_>)> {
        self.args.iter().map(|(name, value)| {
            let value = match (*name, value.parse::<i64>()) {
                ("count", Ok(count)) => count.into(),
                _ => value.as_str().into(),
            };
            (*name, value)
        })
    }

    /// The Fluent key of the message.
    pub fn message_key(&self) -> String {
        format!("config-{}", self.code.as_str().replace(['.', '_'], "-"))
    }
}

/// Makes submitted text safe to repeat on a page or a terminal: no control
/// character, and a bounded length.
pub fn quote(text: &str) -> String {
    let mut quoted: String = text
        .chars()
        .take(LONGEST_QUOTE)
        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
        .collect();
    if text.chars().nth(LONGEST_QUOTE).is_some() {
        quoted.push('…');
    }
    quoted
}
