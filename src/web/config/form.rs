//! What a form of the configurator shows.

use super::{FindingLink, message};
use crate::config::{
    AlertSettings, Config, DAYS, DOES, Destination, Fields, Finding, INCIDENT_KINDS, Input,
    JournalSettings, KINDS, Kind, OPENS, OnNameTaken, ROUTES, Security, Severity, SmtpSettings,
    StoreSettings, WEEKDAYS, locate,
};
use crate::i18n::Language;

/// The query that tells the object of id `new` from the empty form.
pub const EXISTING: &str = "existing";

/// What a form edits.
#[derive(Clone, Debug)]
pub enum Target {
    New(Kind),
    Object(Kind, String),
    Settings,
}

/// The address of the form of a configured object.
pub fn address(kind: Kind, id: &str) -> String {
    let kind = kind.name();
    if id == "new" {
        format!("/config/{kind}/{id}?{EXISTING}")
    } else {
        format!("/config/{kind}/{id}")
    }
}

impl Target {
    /// Where the form with the current values is.
    pub fn address(&self) -> String {
        match self {
            Self::New(kind) => format!("/config/{}/new", kind.name()),
            Self::Object(kind, id) => address(*kind, id),
            Self::Settings => "/config/settings".to_owned(),
        }
    }

    /// Where the form is sent.
    pub fn action(&self) -> String {
        match self {
            Self::New(kind) => format!("/config/{}", kind.name()),
            Self::Object(kind, id) => format!("/config/{}/{id}", kind.name()),
            Self::Settings => "/config/settings".to_owned(),
        }
    }

    pub fn kind(&self) -> Option<Kind> {
        match self {
            Self::New(kind) | Self::Object(kind, _) => Some(*kind),
            Self::Settings => None,
        }
    }
}

/// A finding in words, at a key of the edited object.
pub struct Report {
    key: String,
    text: String,
    code: &'static str,
    is_error: bool,
}

impl Report {
    /// What the validator does not know: a snapshot that is off is a valid choice.
    pub fn snapshot_off(language: Language) -> Self {
        Self {
            key: "snapshot.enabled".to_owned(),
            text: language.text("configurator-settings-snapshot-off"),
            code: "",
            is_error: false,
        }
    }

    /// `None` when the finding is about something else than the edited object.
    pub fn of(
        language: Language,
        finding: &Finding,
        edited: Option<(Kind, usize)>,
    ) -> Option<Self> {
        Some(Self {
            key: own_key(&finding.path, edited)?.to_owned(),
            text: message(language, finding),
            code: finding.code.as_str(),
            is_error: finding.code.severity() == Severity::Error,
        })
    }
}

/// The key inside the edited object, or inside the settings when there is none.
fn own_key(path: &str, edited: Option<(Kind, usize)>) -> Option<&str> {
    match (edited, locate(path)) {
        (Some((kind, index)), Some((at_kind, at_index, key))) => {
            (kind == at_kind && index == at_index).then_some(key)
        }
        (None, None) if !path.is_empty() => Some(path),
        _ => None,
    }
}

pub struct ObjectForm {
    target: Target,
    pub title: String,
    pub action: String,
    /// Where the form sends the removal of its object.
    pub remove: Option<String>,
    pub base_revision: i64,
    /// The typical situations of a destination.
    pub situations: Option<Situations>,
    /// Holds values that are not saved.
    pub is_unsaved: bool,
    pub fields: Vec<Field>,
    /// The fields of the closed block.
    pub advanced: Vec<Field>,
    pub is_advanced_open: bool,
}

pub struct Field {
    /// The title of the group of fields that starts here.
    pub heading: Option<String>,
    pub name: String,
    pub id: String,
    pub label: String,
    pub help: Option<String>,
    /// What the help button opens.
    pub more: Help,
    pub control: Control,
    pub errors: Vec<Note>,
    pub warnings: Vec<Note>,
}

/// The long help of a setting.
pub struct Help {
    /// The accessible name of its button.
    pub button: String,
    pub what: String,
    pub when: String,
    pub safe: String,
    /// For a setting that a person types.
    pub example: Option<String>,
}

/// The typical situations, then the advice that is the same in all of them.
pub struct Situations {
    pub list: Vec<Situation>,
    pub staging: Advice,
}

/// What a receiving application does, and the settings that suit it. Only a text: the
/// person sets the fields.
pub struct Situation {
    pub title: String,
    pub sign: String,
    pub advice: Vec<Advice>,
}

/// The advice for one setting, which its label on the form names.
pub struct Advice {
    pub label: String,
    /// The choice to make, as the form names it.
    pub choice: Option<String>,
    pub reason: String,
}

pub struct Note {
    pub text: String,
    pub code: &'static str,
}

pub enum Control {
    Text {
        value: String,
        placeholder: String,
        is_mono: bool,
        is_number: bool,
    },
    /// The id of a new object, which a script proposes.
    NewId(String),
    /// The id of a configured object.
    FixedId(String),
    Lines(String),
    Checkbox(bool),
    /// Boxes that send one value each under the name of the field.
    Checks(Vec<Choice>),
    Radios(Vec<Choice>),
    /// The folder of the marker, with the place it gives.
    MarkerPlace {
        choices: Vec<Choice>,
        words_before: String,
        place: Option<String>,
        words_after: String,
    },
    Select(Vec<Choice>),
    Route(Vec<Step>),
}

pub struct Choice {
    pub value: String,
    pub label: String,
    pub is_selected: bool,
}

/// One copy of a route.
pub struct Step {
    pub number: usize,
    pub name: String,
    pub id: String,
    pub label: String,
    pub up: String,
    pub down: String,
    pub remove: String,
    pub choices: Vec<Choice>,
    pub errors: Vec<Note>,
    /// Just added or moved.
    pub is_focused: bool,
}

impl Field {
    /// Starts a group of fields under this title.
    fn under(mut self, heading: String) -> Self {
        self.heading = Some(heading);
        self
    }

    pub fn has_notes(&self) -> bool {
        !self.errors.is_empty() || !self.warnings.is_empty()
    }

    /// The ids of the texts that belong to the control.
    pub fn described_by(&self) -> String {
        let mut ids = Vec::new();
        if matches!(self.control, Control::MarkerPlace { .. }) {
            ids.push(format!("{}-resolved", self.id));
        }
        if self.help.is_some() {
            ids.push(format!("{}-help", self.id));
        }
        if self.has_notes() {
            ids.push(format!("{}-notes", self.id));
        }
        ids.join(" ")
    }
}

impl ObjectForm {
    pub fn new(
        language: Language,
        config: &Config,
        target: Target,
        values: &Fields,
        base_revision: i64,
        reports: &[Report],
    ) -> Self {
        let builder = Builder {
            language,
            config,
            values,
            reports,
        };
        let title = match &target {
            Target::New(kind) => language.text(&format!("configurator-{}-new", kind.name())),
            Target::Object(kind, id) => {
                let names = [
                    ("object", object_title(language, *kind)),
                    ("name", name(config, *kind, id).to_owned()),
                ];
                language.text_with("configurator-form-title", names)
            }
            Target::Settings => language.text("configurator-settings"),
        };
        let fields = builder.fields(&target);
        let advanced = match target.kind() {
            Some(Kind::Destination) => builder.advanced(),
            _ => Vec::new(),
        };
        let is_advanced_open =
            advanced.iter().any(Field::has_notes) || !has_default_advanced_settings(values);
        Self {
            title,
            action: target.action(),
            remove: match &target {
                Target::Object(..) => Some(format!("{}/remove", target.action())),
                _ => None,
            },
            base_revision,
            situations: match target.kind() {
                Some(Kind::Destination) => Some(situations(language)),
                _ => None,
            },
            is_unsaved: false,
            fields,
            advanced,
            is_advanced_open,
            target,
        }
    }

    pub fn kind(&self) -> Option<Kind> {
        self.target.kind()
    }

    pub fn is_new(&self) -> bool {
        matches!(self.target, Target::New(_))
    }

    pub fn is_settings(&self) -> bool {
        matches!(self.target, Target::Settings)
    }

    /// Puts the focus on a step of the route.
    pub fn focus_step(&mut self, index: usize) {
        for field in &mut self.fields {
            if let Control::Route(steps) = &mut field.control
                && let Some(step) = steps.get_mut(index)
            {
                step.is_focused = true;
            }
        }
    }

    /// The way to the field or step of a report.
    pub fn link(&self, language: Language, report: &Report) -> FindingLink {
        let key = report.key.as_str();
        let mut place = None;
        for field in self.fields.iter().chain(&self.advanced) {
            if belongs(key, &field.name) {
                place = Some((&field.label, &field.id));
            }
            if let Control::Route(steps) = &field.control
                && let Some(step) = steps.iter().find(|step| step.holds(key))
            {
                place = Some((&step.label, &step.id));
            }
        }
        let Some((label, id)) = place else {
            return FindingLink {
                text: report.text.clone(),
                code: report.code,
                href: None,
            };
        };
        let args = [("place", label.as_str()), ("message", &report.text)];
        FindingLink {
            text: language.text_with("configurator-finding", args),
            code: report.code,
            href: Some(format!("#{id}")),
        }
    }
}

/// The advice is for the fields of a destination: their labels and choices come from there.
fn situations(language: Language) -> Situations {
    let form = |key: &str| language.text(&format!("configurator-destination-{key}"));
    let situation = |(name, marker_place): (&str, &str)| {
        let own = |key: &str| language.text(&format!("situation-{name}.{key}"));
        let advice = |key: &str, choice: Option<String>| Advice {
            label: form(key),
            choice,
            reason: own(key),
        };
        Situation {
            title: language.text(&format!("situation-{name}")),
            sign: own("sign"),
            advice: vec![
                advice("consumer", Some(form(&format!("consumer-{name}")))),
                advice("allow-delete", None),
                advice("marker-place", Some(form(marker_place))),
            ],
        }
    };
    let list = [
        ("takes", "marker-parent"),
        ("keeps", "marker-inside"),
        ("unknown", "marker-parent"),
    ];
    Situations {
        list: list.map(situation).into(),
        staging: Advice {
            label: form("staging"),
            choice: None,
            reason: language.text("situation-staging"),
        },
    }
}

/// The way to another object than the edited one.
pub fn link_to_object(
    language: Language,
    finding: &Finding,
    object: impl Fn(Kind, usize) -> Option<(String, String)>,
) -> FindingLink {
    let message = message(language, finding);
    let code = finding.code.as_str();
    let place = locate(&finding.path)
        .and_then(|(kind, index, key)| Some((kind, object(kind, index)?, key)));
    let Some((kind, (id, name), key)) = place else {
        return FindingLink {
            text: message,
            code,
            href: None,
        };
    };
    let names = [("object", object_title(language, kind)), ("name", name)];
    let mut place = language.text_with("configurator-object", names);
    let step = key
        .strip_prefix("route[")
        .and_then(|key| key.split_once(']'));
    if let Some((step, _)) = step
        && let Ok(step) = step.parse::<usize>()
    {
        let args = [("place", place), ("number", (step + 1).to_string())];
        place = language.text_with("configurator-object-step", args);
    }
    let args = [("place", place), ("message", message)];
    FindingLink {
        text: language.text_with("configurator-finding", args),
        code,
        href: Some(address(kind, &id)),
    }
}

fn object_title(language: Language, kind: Kind) -> String {
    language.text(&format!("configurator-{}-title", kind.name()))
}

/// The name shown of a configured object, its id when it is gone.
fn name<'c>(config: &'c Config, kind: Kind, id: &'c str) -> &'c str {
    let name = match kind {
        Kind::Destination => {
            let mut destinations = config.destinations.iter();
            destinations.find(|it| it.id == id).map(Destination::name)
        }
        Kind::Queue => {
            let mut queues = config.queues.iter();
            queues.find(|it| it.id == id).map(|it| it.label.as_str())
        }
        Kind::Input => config.inputs.iter().find(|it| it.id == id).map(Input::name),
        Kind::Entry => {
            let mut entries = config.entries.iter();
            entries.find(|it| it.id == id).map(|it| it.label.as_str())
        }
    };
    name.unwrap_or(id)
}

/// Whether a key is the one of the field, or lies inside it: `ignore[2]`.
fn belongs(key: &str, field: &str) -> bool {
    key.strip_prefix(field)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('['))
}

fn has_default_advanced_settings(values: &Fields) -> bool {
    let timeout = values.get("copy_timeout").trim();
    !values.is_on("watches_subfolders")
        && matches!(values.get("on_name_taken"), "" | "suffix")
        && values.get("file_mode").is_empty()
        && values.get("file_group").is_empty()
        && !values.is_on("choose_folder")
        && values.get("subfolder").is_empty()
        && values.get("exclude").is_empty()
        && (timeout.is_empty() || timeout == Destination::COPY_TIMEOUT.to_string())
}

/// Where Pointsman looks for the marker of a destination.
fn marker_place(values: &Fields) -> Option<String> {
    let (folder, marker) = (values.get("path"), values.get("marker"));
    if marker.is_empty() || !folder.starts_with('/') {
        return None;
    }
    let folder = if values.is_on("marker_in_parent") {
        folder.rsplit_once('/')?.0
    } else {
        folder
    };
    Some(format!("{folder}/{marker}"))
}

struct Builder<'a> {
    language: Language,
    config: &'a Config,
    values: &'a Fields,
    reports: &'a [Report],
}

impl Builder<'_> {
    fn fields(&self, target: &Target) -> Vec<Field> {
        let Some(kind) = target.kind() else {
            return self.settings();
        };
        let label = match kind {
            Kind::Destination | Kind::Input => self.text("label", "label-optional"),
            Kind::Queue | Kind::Entry => self.text("label", "label"),
        };
        let mut fields = vec![label, self.id(target)];
        match kind {
            Kind::Destination => fields.extend(self.destination()),
            Kind::Queue => {}
            Kind::Input => fields.extend(self.input()),
            Kind::Entry => fields.extend(self.entry()),
        }
        fields
    }

    fn id(&self, target: &Target) -> Field {
        match target {
            Target::Object(_, id) => self.field("id", "id-fixed", Control::FixedId(id.clone())),
            _ => {
                let typed = self.values.get("id").to_owned();
                self.field("id", "id", Control::NewId(typed))
            }
        }
    }

    fn destination(&self) -> Vec<Field> {
        let consumer = [
            ("takes", "destination-consumer-takes"),
            ("keeps", "destination-consumer-keeps"),
            ("unknown", "destination-consumer-unknown"),
        ];
        let places = [
            ("false", "destination-marker-inside"),
            ("true", "destination-marker-parent"),
        ];
        let key = "configurator-destination-marker-resolved";
        let words = self.language.text_with(key, [("path", "%path%")]);
        let (words_before, words_after) = words.split_once("%path%").unwrap_or((&words, ""));
        let place = Control::MarkerPlace {
            choices: self.choices("marker_in_parent", &places, "false"),
            words_before: words_before.to_owned(),
            place: marker_place(self.values),
            words_after: words_after.to_owned(),
        };
        vec![
            self.mono("path", "destination-path"),
            self.radios("consumer", "destination-consumer", &consumer, "unknown"),
            self.number("expect_taken_within", "destination-taken-within", None),
            self.checkbox("allow_delete", "destination-allow-delete"),
            self.mono("marker", "destination-marker"),
            self.field("marker_in_parent", "destination-marker-place", place),
            self.mono("staging", "destination-staging"),
        ]
    }

    fn advanced(&self) -> Vec<Field> {
        let collision = [
            (OnNameTaken::Suffix.as_str(), "destination-collision-suffix"),
            (OnNameTaken::Refuse.as_str(), "destination-collision-refuse"),
        ];
        let exclude = Control::Lines(self.values.get("exclude").to_owned());
        vec![
            self.checkbox("choose_folder", "destination-choose-folder"),
            self.mono("subfolder", "destination-subfolder"),
            self.field("exclude", "destination-exclude", exclude),
            self.checkbox("watches_subfolders", "destination-watches-subfolders"),
            self.radios(
                "on_name_taken",
                "destination-collision",
                &collision,
                "suffix",
            ),
            self.mono("file_mode", "destination-file-mode"),
            self.number("file_group", "destination-file-group", None),
            self.number(
                "copy_timeout",
                "destination-copy-timeout",
                Some(Destination::COPY_TIMEOUT),
            ),
        ]
    }

    fn input(&self) -> Vec<Field> {
        let number = |name, key, default| self.number(name, key, Some(default));
        let ignore = Control::Lines(self.values.get("ignore").to_owned());
        vec![
            self.mono("path", "input-path"),
            self.queue("queue", "input-queue"),
            number("scan_interval", "input-scan-interval", Input::SCAN_INTERVAL),
            number("quiet_period", "input-quiet-period", Input::QUIET_PERIOD),
            self.checkbox("check_complete", "input-check-complete"),
            number("reappear_days", "input-reappear", Input::REAPPEAR_DAYS),
            self.field("ignore", "input-ignore", ignore),
        ]
    }

    fn entry(&self) -> Vec<Field> {
        let does = [(ROUTES, "entry-does-route"), (OPENS, "entry-does-open")];
        vec![
            self.text("description", "entry-description"),
            self.queue("queue", "entry-queue"),
            self.radios(DOES, "entry-does", &does, ROUTES),
            self.route(),
            self.queue("opens", "entry-opens"),
        ]
    }

    fn settings(&self) -> Vec<Field> {
        let store = StoreSettings::default();
        vec![
            self.number(
                "store.min_free_mb",
                "settings-min-free",
                Some(store.min_free_mb),
            ),
            self.checkbox("snapshot.enabled", "settings-snapshot"),
            self.mono("snapshot.at", "settings-snapshot-at"),
            self.checkbox("store.purge", "settings-purge"),
            self.number(
                "store.retention_days",
                "settings-originals",
                Some(store.retention_days),
            ),
            self.number(
                "store.fingerprint_days",
                "settings-fingerprints",
                Some(store.fingerprint_days),
            ),
            self.number(
                "journal.retention_days",
                "settings-journal",
                Some(JournalSettings::default().retention_days),
            ),
            self.mono("smtp.host", "settings-mail-host")
                .under(self.language.text("configurator-settings-mail")),
            self.number("smtp.port", "settings-mail-port", Some(SmtpSettings::PORT)),
            self.radios(
                "smtp.security",
                "settings-mail-security",
                &[
                    (
                        Security::Starttls.as_str(),
                        "settings-mail-security-starttls",
                    ),
                    (Security::Tls.as_str(), "settings-mail-security-tls"),
                ],
                Security::Starttls.as_str(),
            ),
            self.mono("smtp.user", "settings-mail-user"),
            self.mono("smtp.sender", "settings-mail-sender"),
            self.mono("smtp.recipient", "settings-mail-recipient"),
            self.kinds()
                .under(self.language.text("configurator-settings-alerts")),
            self.radios(
                "alerts.language",
                "settings-alert-language",
                &[
                    ("en", "settings-alert-language-en"),
                    ("fr", "settings-alert-language-fr"),
                ],
                "en",
            ),
            self.checkbox("alerts.arrival", "settings-alert-arrival"),
            self.number(
                "alerts.arrival_pause",
                "settings-alert-arrival-pause",
                Some(AlertSettings::ARRIVAL_PAUSE),
            ),
            self.days(),
            self.mono("alerts.digest_at", "settings-digest-at"),
            self.mono("address", "settings-address"),
        ]
    }

    /// One box for each kind of incident, named as the incidents page names it.
    fn kinds(&self) -> Field {
        let chosen: Vec<&str> = self.values.every(KINDS).collect();
        let choice = |kind: &str| Choice {
            value: kind.to_owned(),
            label: (self.language).text(&format!("incident-{}", kind.replace('_', "-"))),
            is_selected: chosen.contains(&kind),
        };
        let choices = INCIDENT_KINDS.into_iter().map(choice).collect();
        self.field(KINDS, "settings-alert-kinds", Control::Checks(choices))
    }

    /// One box for each day of the week.
    fn days(&self) -> Field {
        let chosen: Vec<&str> = self.values.every(DAYS).collect();
        let choice = |(day, _): (&str, _)| Choice {
            value: day.to_owned(),
            label: (self.language).text(&format!("configurator-settings-digest-day-{day}")),
            is_selected: chosen.contains(&day),
        };
        let choices = WEEKDAYS.into_iter().map(choice).collect();
        self.field(DAYS, "settings-digest-days", Control::Checks(choices))
    }

    // ---- controls ----

    /// `key` is the end of the Fluent key of the label; the one of the short help adds
    /// `-help`, and the long help is `help-` and the same end.
    fn field(&self, name: &str, key: &str, control: Control) -> Field {
        let notes = |is_error: bool| {
            let is_own = |report: &&Report| {
                report.is_error == is_error && belongs(&report.key, name) && !self.is_step(report)
            };
            self.reports.iter().filter(is_own).map(note).collect()
        };
        let label = self.language.text(&format!("configurator-{key}"));
        Field {
            heading: None,
            name: name.to_owned(),
            id: dom_id(name),
            more: self.more(key, &label, &control),
            label,
            help: match control {
                Control::MarkerPlace { .. } => None,
                _ => Some(self.language.text(&format!("configurator-{key}-help"))),
            },
            control,
            errors: notes(true),
            warnings: notes(false),
        }
    }

    fn more(&self, key: &str, label: &str, control: &Control) -> Help {
        // The same setting under two labels.
        let key = match key {
            "label-optional" => "label",
            "id-fixed" => "id",
            key => key,
        };
        let text = |part: &str| self.language.text(&format!("help-{key}.{part}"));
        let is_typed = matches!(
            control,
            Control::Text { .. } | Control::NewId(_) | Control::FixedId(_) | Control::Lines(_)
        );
        let label = [("label", label)];
        Help {
            button: self.language.text_with("configurator-help-button", label),
            what: text("what"),
            when: text("when"),
            safe: text("safe"),
            example: is_typed.then(|| text("example")),
        }
    }

    fn text(&self, name: &str, key: &str) -> Field {
        let control = Control::Text {
            value: self.values.get(name).to_owned(),
            placeholder: String::new(),
            is_mono: false,
            is_number: false,
        };
        self.field(name, key, control)
    }

    fn mono(&self, name: &str, key: &str) -> Field {
        let control = Control::Text {
            value: self.values.get(name).to_owned(),
            placeholder: String::new(),
            is_mono: true,
            is_number: false,
        };
        self.field(name, key, control)
    }

    /// An empty field stands for the default, which shows in its place.
    fn number(&self, name: &str, key: &str, default: Option<i64>) -> Field {
        let control = Control::Text {
            value: self.values.get(name).to_owned(),
            placeholder: default.map(|it| it.to_string()).unwrap_or_default(),
            is_mono: false,
            is_number: true,
        };
        self.field(name, key, control)
    }

    fn checkbox(&self, name: &str, key: &str) -> Field {
        self.field(name, key, Control::Checkbox(self.values.is_on(name)))
    }

    fn radios(&self, name: &str, key: &str, choices: &[(&str, &str)], default: &str) -> Field {
        let choices = self.choices(name, choices, default);
        self.field(name, key, Control::Radios(choices))
    }

    fn choices(&self, name: &str, choices: &[(&str, &str)], default: &str) -> Vec<Choice> {
        let value = match self.values.get(name) {
            "" => default,
            value => value,
        };
        let choice = |(choice, key): &(&str, &str)| Choice {
            value: (*choice).to_owned(),
            label: self.language.text(&format!("configurator-{key}")),
            is_selected: *choice == value,
        };
        choices.iter().map(choice).collect()
    }

    fn queue(&self, name: &str, key: &str) -> Field {
        let queues = self.config.queues.iter();
        let queues = queues.map(|queue| (queue.id.as_str(), queue.label.as_str()));
        let choices = self.options(self.values.get(name), queues);
        self.field(name, key, Control::Select(choices))
    }

    /// The options of a list, where no choice is made for the person.
    fn options<'c>(
        &self,
        value: &str,
        objects: impl Iterator<Item = (&'c str, &'c str)>,
    ) -> Vec<Choice> {
        let mut choices = vec![Choice {
            value: String::new(),
            label: self.language.text("configurator-choose"),
            is_selected: value.is_empty(),
        }];
        choices.extend(objects.map(|(id, name)| Choice {
            value: id.to_owned(),
            label: name.to_owned(),
            is_selected: id == value,
        }));
        // What was chosen stays on the form, even when it is gone.
        if !choices.iter().any(|choice| choice.is_selected) {
            choices.push(Choice {
                value: value.to_owned(),
                label: value.to_owned(),
                is_selected: true,
            });
        }
        choices
    }

    fn route(&self) -> Field {
        let destinations = || {
            let destinations = self.config.destinations.iter();
            destinations.map(|it| (it.id.as_str(), it.name()))
        };
        let step = |(index, id): (usize, &str)| {
            let number = index + 1;
            let name = format!("route[{index}].copy");
            let text = |key: &str| {
                let key = format!("configurator-route-{key}");
                self.language.text_with(&key, [("number", number)])
            };
            let mut step = Step {
                number,
                id: dom_id(&name),
                name,
                label: text("step"),
                up: text("up"),
                down: text("down"),
                remove: text("remove"),
                choices: self.options(id, destinations()),
                errors: Vec::new(),
                is_focused: false,
            };
            let own = self.reports.iter().filter(|it| step.holds(&it.key));
            step.errors = own.map(note).collect();
            step
        };
        let mut steps = self.values.steps();
        if steps.is_empty() {
            // A script sends none for an entry that opens a queue.
            steps.push("");
        }
        let steps = steps.into_iter().enumerate().map(step).collect();
        self.field("route", "entry-route", Control::Route(steps))
    }

    /// Whether the report shows under a step of the route.
    fn is_step(&self, report: &Report) -> bool {
        let steps = self.values.steps().len();
        (0..steps).any(|index| step_holds(index, &report.key))
    }
}

impl Step {
    /// Whether a key is this step, or inside it.
    fn holds(&self, key: &str) -> bool {
        step_holds(self.number - 1, key)
    }
}

fn step_holds(index: usize, key: &str) -> bool {
    key.strip_prefix(&format!("route[{index}]"))
        .is_some_and(|rest| rest.is_empty() || rest == ".copy")
}

fn note(report: &Report) -> Note {
    Note {
        text: report.text.clone(),
        code: report.code,
    }
}

/// The name of a field as an id that an address can hold.
fn dom_id(name: &str) -> String {
    let id = name.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    format!("field-{id}")
}
