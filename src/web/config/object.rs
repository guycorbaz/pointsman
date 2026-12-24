//! The forms of the objects and of the settings: each save is a whole revision.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::FormRejection;
use axum::extract::{Form, FromRequestParts, Path, Query, RawQuery};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Redirect, Response};

use super::form::{EXISTING, ObjectForm, Report, Target, link_to_object};
use super::{
    Administrator, CONFIRM_PURGE, FindingLink, Outcome, Unconfirmed, config_page, editable, mail,
    message, page_with_form, ready,
};
use crate::auth::ConfigActor;
use crate::config::{self, Code, Config, Draft, Fields, Finding, Kind};
use crate::i18n::Language;
use crate::store::{self, Activation, ActivationError, Error, PurgeWarning, Source};
use crate::web::Server;
use crate::web::page::{self, Context, Failure, Page, blocking};

type Submitted = Result<Form<Vec<(String, String)>>, FormRejection>;

/// The form of an object, or the empty one for the id `new`. A file may hold an object
/// of that id: its address says so.
pub async fn open(
    language: Language,
    _: Administrator,
    Extension(context): Extension<Arc<Context>>,
    Path((kind, id)): Path<(String, String)>,
    RawQuery(query): RawQuery,
) -> Response {
    let Some(kind) = Kind::from_name(&kind) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let target = if id == "new" && query.as_deref() != Some(EXISTING) {
        Target::New(kind)
    } else {
        Target::Object(kind, id)
    };
    show_form(language, context, target, Outcome::None)
}

#[derive(serde::Deserialize)]
pub struct SettingsQuery {
    /// What a change of the mail password or a test email led to.
    notice: Option<String>,
}

pub async fn open_settings(
    language: Language,
    _: Administrator,
    Extension(context): Extension<Arc<Context>>,
    Query(SettingsQuery { notice }): Query<SettingsQuery>,
) -> Response {
    let outcome = notice.map_or(Outcome::None, |notice| mail::outcome(language, &notice));
    show_form(language, context, Target::Settings, outcome)
}

fn show_form(
    language: Language,
    context: Arc<Context>,
    target: Target,
    outcome: Outcome,
) -> Response {
    let page = Page::new(language, context);
    let form = match editable(&page.context) {
        None => return Redirect::to("/config").into_response(),
        Some(config) => current_values(&config, &target).map(|values| {
            let base = base_revision(&page.context);
            ObjectForm::new(language, &config, target, &values, base, &[])
        }),
    };
    match form {
        Some(form) => page_with_form(StatusCode::OK, page, outcome, Some(form), None),
        None => not_found(page),
    }
}

/// The values that a form opens with; `None` when its object does not exist.
fn current_values(config: &Config, target: &Target) -> Option<Fields> {
    match target {
        Target::New(kind) => Some(Fields::of_new(*kind)),
        Target::Object(kind, id) => Fields::of_object(config, *kind, id),
        Target::Settings => Some(Fields::of_settings(config)),
    }
}

/// 0 before the first revision.
fn base_revision(context: &Context) -> i64 {
    context.active.as_ref().map_or(0, |active| active.number)
}

fn not_found(page: Page) -> Response {
    page::message(StatusCode::NOT_FOUND, page, "configurator-not-found")
}

/// The address that a browser shows after an add, a removal or a move: it has no page
/// of its own.
pub async fn leave(_: Administrator, Path(names): Path<HashMap<String, String>>) -> Response {
    let kind = names.get("kind").and_then(|kind| Kind::from_name(kind));
    match kind {
        Some(_) => Redirect::to("/config").into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn add(
    request: Submission,
    Path(kind): Path<String>,
    form: Submitted,
) -> Result<Response, Failure> {
    request.run(object(&kind, None), Change::Save, form).await
}

pub async fn change(
    request: Submission,
    Path((kind, id)): Path<(String, String)>,
    form: Submitted,
) -> Result<Response, Failure> {
    let target = object(&kind, Some(id));
    request.run(target, Change::Save, form).await
}

pub async fn save_settings(request: Submission, form: Submitted) -> Result<Response, Failure> {
    let target = Some(Target::Settings);
    request.run(target, Change::Save, form).await
}

pub async fn remove(
    request: Submission,
    Path((kind, id)): Path<(String, String)>,
    form: Submitted,
) -> Result<Response, Failure> {
    let target = object(&kind, Some(id));
    request.run(target, Change::Remove, form).await
}

pub async fn shift(
    request: Submission,
    Path((kind, id)): Path<(String, String)>,
    form: Submitted,
) -> Result<Response, Failure> {
    let target = object(&kind, Some(id)).filter(|target| target.kind() == Some(Kind::Entry));
    request.run(target, Change::Move, form).await
}

fn object(kind: &str, id: Option<String>) -> Option<Target> {
    let kind = Kind::from_name(kind)?;
    Some(match id {
        None => Target::New(kind),
        Some(id) => Target::Object(kind, id),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Save,
    Remove,
    Move,
}

/// What every change of the configuration needs.
pub struct Submission {
    language: Language,
    actor: ConfigActor,
    server: Server,
    context: Arc<Context>,
}

impl FromRequestParts<Server> for Submission {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, server: &Server) -> Result<Self, Response> {
        let Administrator(actor) = Administrator::from_request_parts(parts, server)
            .await
            .map_err(IntoResponse::into_response)?;
        let Extension(context) = Extension::from_request_parts(parts, server)
            .await
            .map_err(IntoResponse::into_response)?;
        let Ok(language) = Language::from_request_parts(parts, server).await;
        Ok(Self {
            language,
            actor,
            server: server.clone(),
            context,
        })
    }
}

impl Submission {
    async fn run(
        self,
        target: Option<Target>,
        change: Change,
        form: Submitted,
    ) -> Result<Response, Failure> {
        let Some(target) = target else {
            return Ok(StatusCode::NOT_FOUND.into_response());
        };
        let Some(before) = editable(&self.context).map(Cow::into_owned) else {
            return Ok(Redirect::to("/config").into_response());
        };
        let fields = form.ok().map(|Form(fields)| Fields::new(fields));
        let fields = fields.filter(|fields| {
            change != Change::Move || matches!(fields.get("direction"), "up" | "down")
        });
        let base = |fields: &Fields| fields.get("base_revision").parse().ok();
        let Some((fields, base)) =
            fields.and_then(|fields| base(&fields).map(|base| (fields, base)))
        else {
            let page = Page::new(self.language, self.context);
            let key = "configurator-form-unreadable";
            return Ok(page::message(StatusCode::BAD_REQUEST, page, key));
        };
        let language = self.language;
        let edit = Edit {
            submission: self,
            target,
            fields,
            base,
            before,
        };
        blocking(language, move || edit.run(change)).await
    }
}

/// One change, sent by a form that was opened on revision `base`.
struct Edit {
    submission: Submission,
    target: Target,
    fields: Fields,
    base: i64,
    before: Config,
}

impl Edit {
    fn run(self, change: Change) -> Result<Response, Error> {
        let language = self.submission.language;
        if change == Change::Save && self.target.kind() == Some(Kind::Entry) {
            let step = self.fields.get("step").to_owned();
            if !step.is_empty() {
                return Ok(self.with_step_changed(&step));
            }
        }
        let active = base_revision(&self.submission.context);
        if self.base != active {
            let context = self.submission.context.clone();
            let stale = store::stale(self.base, active);
            return Ok(self.refused(context, change, None, &[stale]));
        }

        let mut draft = Draft::new(&self.before);
        let place = match &self.target {
            Target::Object(kind, id) => match draft.position(*kind, id) {
                Some(index) => Some((*kind, index)),
                None => {
                    let page = Page::new(language, self.submission.context);
                    return Ok(not_found(page));
                }
            },
            Target::New(_) | Target::Settings => None,
        };
        let edited = match (change, &self.target, place) {
            (Change::Save, _, Some((kind, index))) => {
                draft.replace(kind, index, &self.fields);
                place
            }
            (Change::Save, Target::New(kind), None) => {
                Some((*kind, draft.add(*kind, &self.fields)))
            }
            (Change::Remove, _, Some((kind, index))) => {
                draft.remove(kind, index);
                None
            }
            (Change::Move, _, Some((_, index))) => {
                if !draft.move_entry(index, self.fields.get("direction") == "up") {
                    let page = Page::new(language, self.submission.context);
                    let done = Outcome::done(language.text("import-no-change"));
                    return Ok(config_page(StatusCode::OK, page, done));
                }
                None
            }
            _ => {
                draft.set_settings(&self.fields);
                None
            }
        };

        let text = draft.to_toml();
        let Submission { server, actor, .. } = &self.submission;
        let base = Some(self.base);
        let (store, source) = (&server.store, Source::Configurator);
        let result = if self.fields.get(CONFIRM_PURGE) == "yes" {
            store.activate_confirmed(&text, source, base, actor)
        } else {
            store.activate_revision(&text, source, base, actor)
        };
        let context = Arc::new(Context::load(server, actor.actor())?);
        match result {
            Ok(activation) => self.saved(context, change, &draft, edited, &text, &activation),
            Err(ActivationError::Refused(findings)) => {
                Ok(self.refused(context, change, Some((&draft, edited)), &findings))
            }
            Err(ActivationError::Unconfirmed(warning)) => Ok(self.unconfirmed(context, &warning)),
            Err(ActivationError::Store(error)) => Err(error),
        }
    }

    /// Asks for a confirmation, with what was typed. Nothing is saved.
    fn unconfirmed(self, context: Arc<Context>, warning: &PurgeWarning) -> Response {
        let language = self.submission.language;
        let fields = self.fields.all();
        let fields = fields.filter(|(name, _)| *name != CONFIRM_PURGE);
        let question = Unconfirmed {
            warning: warning.texts(language).into(),
            action: self.target.action(),
            fields: fields
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
            cancel: self.target.address(),
        };
        let page = Page::new(language, context);
        config_page(StatusCode::OK, page, Outcome::Unconfirmed(question))
    }

    /// Shows the form again with one step added, moved or removed. Nothing is saved.
    fn with_step_changed(mut self, change: &str) -> Response {
        let mut steps: Vec<String> = self.fields.steps().into_iter().map(str::to_owned).collect();
        let last = steps.len().saturating_sub(1);
        let (action, index) = change.split_once('-').unwrap_or((change, ""));
        let index = index.parse().ok().filter(|index| *index <= last);
        let focus = match (action, index) {
            ("add", _) => {
                steps.push(String::new());
                steps.len() - 1
            }
            ("up", Some(index)) if index > 0 => {
                steps.swap(index, index - 1);
                index - 1
            }
            ("down", Some(index)) if index < last => {
                steps.swap(index, index + 1);
                index + 1
            }
            ("remove", Some(index)) if last > 0 => {
                steps.remove(index);
                index.min(last - 1)
            }
            (_, index) => index.unwrap_or_default(),
        };
        self.fields
            .set_steps(&steps.iter().map(String::as_str).collect::<Vec<_>>());
        let language = self.submission.language;
        let mut form = ObjectForm::new(
            language,
            &self.before,
            self.target,
            &self.fields,
            self.base,
            &[],
        );
        form.is_unsaved = true;
        form.focus_step(focus);
        let page = Page::new(language, self.submission.context);
        page_with_form(StatusCode::OK, page, Outcome::None, Some(form), None)
    }

    /// The page for a change that stored nothing because of `findings`. The form keeps
    /// what was typed, and stays based on the revision that it was opened on.
    fn refused(
        mut self,
        context: Arc<Context>,
        change: Change,
        draft: Option<(&Draft, Option<(Kind, usize)>)>,
        findings: &[Finding],
    ) -> Response {
        let language = self.submission.language;
        let page = Page::new(language, context);
        let Some(config) = editable(&page.context).map(Cow::into_owned) else {
            return Redirect::to("/config").into_response();
        };
        let stale = findings.iter().find(|it| it.code == Code::RevisionStale);
        let mut reports = Vec::new();
        let mut elsewhere = Vec::new();
        if stale.is_none() {
            for finding in findings {
                let mut finding = finding.clone();
                let mut edited = None;
                if let Some((draft, Some((kind, index)))) = draft {
                    draft.at_edited(&mut finding, kind, index);
                    edited = Some((kind, index));
                }
                match Report::of(language, &finding, edited) {
                    Some(report) => reports.push(report),
                    None => elsewhere.push(finding),
                }
            }
        }
        // A client may send a removal without the fields of the form.
        if change == Change::Remove
            && !self.fields.has("label")
            && let Some(values) = current_values(&config, &self.target)
        {
            self.fields = values;
        }
        let reload = match change {
            Change::Move => "/config".to_owned(),
            Change::Save | Change::Remove => self.target.address(),
        };
        let form = (change != Change::Move).then(|| {
            let (target, fields) = (self.target, &self.fields);
            let mut form = ObjectForm::new(language, &config, target, fields, self.base, &reports);
            form.is_unsaved = change == Change::Save;
            form
        });
        if let Some(stale) = stale {
            let outcome = Outcome::Problem {
                text: message(language, stale),
                reload: Some(reload),
            };
            return page_with_form(StatusCode::CONFLICT, page, outcome, form, None);
        }
        let errors = links(
            language,
            form.as_ref(),
            &reports,
            &elsewhere,
            draft.map(|(draft, _)| draft),
        );
        let outcome = Outcome::NotSaved {
            title: language.text_with("configurator-errors-summary", [("count", errors.len())]),
            errors,
        };
        page_with_form(StatusCode::UNPROCESSABLE_ENTITY, page, outcome, form, None)
    }

    /// The page after a change. The form stays open when its object has warnings.
    fn saved(
        self,
        context: Arc<Context>,
        change: Change,
        draft: &Draft,
        edited: Option<(Kind, usize)>,
        text: &str,
        activation: &Activation,
    ) -> Result<Response, Error> {
        let Submission {
            language, server, ..
        } = self.submission;
        let page = Page::new(language, context);
        let (number, done) = match activation {
            Activation::Added { number } => {
                let args = [("number", number.to_string())];
                (number, language.text_with("configurator-saved", args))
            }
            Activation::Unchanged { number } => (number, language.text("import-no-change")),
        };
        // Accepted just above.
        let Ok(mut checked) = config::parse_toml(text, server.store.data_folders()) else {
            return Ok(config_page(StatusCode::OK, page, Outcome::done(done)));
        };
        config::check_folders(&mut checked);

        let mut reports = Vec::new();
        let mut elsewhere = Vec::new();
        for finding in checked.warnings {
            match Report::of(language, &finding, edited) {
                Some(report) if change == Change::Save => reports.push(report),
                _ => elsewhere.push(finding),
            }
        }
        let is_settings = matches!(self.target, Target::Settings);
        if is_settings && !checked.config.snapshot.enabled {
            reports.push(Report::snapshot_off(language));
        }
        let target = match (self.target, edited) {
            (Target::New(kind), Some((_, index))) => {
                let id = draft.object(kind, index).map_or("", |(id, _)| id);
                Target::Object(kind, id.to_owned())
            }
            (target, _) => target,
        };
        let values = (!reports.is_empty())
            .then(|| current_values(&checked.config, &target))
            .flatten();
        let form = values.map(|values| {
            let config = &checked.config;
            ObjectForm::new(language, config, target, &values, *number, &reports)
        });
        let warnings = links(language, form.as_ref(), &reports, &elsewhere, Some(draft));
        let outcome = Outcome::Done {
            text: done,
            warnings_title: (!warnings.is_empty()).then(|| {
                language.text_with("configurator-warnings-title", [("count", warnings.len())])
            }),
            warnings,
        };
        let ready = ready(language, &self.before, &checked.config);
        Ok(page_with_form(StatusCode::OK, page, outcome, form, ready))
    }
}

/// The findings of the form, then those of the other objects.
fn links(
    language: Language,
    form: Option<&ObjectForm>,
    reports: &[Report],
    elsewhere: &[Finding],
    draft: Option<&Draft>,
) -> Vec<FindingLink> {
    let own = reports
        .iter()
        .filter_map(|report| Some(form?.link(language, report)));
    let others = elsewhere.iter().map(|finding| {
        link_to_object(language, finding, |kind, index| {
            let (id, name) = draft?.object(kind, index)?;
            Some((id.to_owned(), name.to_owned()))
        })
    });
    own.chain(others).collect()
}
