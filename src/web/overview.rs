//! The page `/`: what waits in each queue, and what each input leaves behind.

use std::sync::Arc;

use askama::Template;
use axum::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use jiff::Timestamp;

use super::page::{Context, InputLine, Page, QueueLine, render};
use super::words;
use crate::i18n::Language;
use crate::intake::{InputStatus, Reason, Space};
use crate::routing::Activity;

#[derive(Template)]
#[template(path = "overview.html")]
struct Overview {
    page: Page,
    running: Option<RunningRouting>,
    queues: Vec<QueueRow>,
    /// Empty when no input has anything to show.
    inputs: Vec<InputRow>,
}

struct RunningRouting {
    text: String,
    details: String,
}

struct QueueRow {
    id: String,
    label: String,
    count: String,
    oldest: Option<String>,
    held: Option<String>,
    partial: Option<String>,
}

struct InputRow {
    label: String,
    state: String,
    is_problem: bool,
    not_taken: Option<NotTaken>,
}

struct NotTaken {
    total: String,
    reasons: Vec<String>,
    /// Whether a person has to move or rename files.
    needs_help: bool,
}

pub async fn show(language: Language, Extension(context): Extension<Arc<Context>>) -> Response {
    if let [queue] = context.queues.as_slice()
        && !needs_attention(&context)
    {
        return Redirect::to(&format!("/queues/{}", queue.id)).into_response();
    }
    let now = Timestamp::now();
    let some = |key, count: u64| (count > 0).then(|| language.text_with(key, [("count", count)]));
    let queues = context
        .queues
        .iter()
        .map(|queue| QueueRow {
            id: queue.id.clone(),
            label: queue.label.clone(),
            count: language.text_with("overview-count", [("count", queue.waiting.count)]),
            oldest: queue.waiting.oldest.map(|oldest| {
                let age = words::age(language, oldest, now);
                language.text_with("overview-oldest", [("age", age)])
            }),
            held: some("overview-held", queue.waiting.held),
            partial: some("overview-partial", queue.waiting.partial),
        })
        .collect();
    let has_news = |input: &InputLine| {
        input
            .status
            .as_ref()
            .is_some_and(|status| status.needs_attention() || !status.not_taken.is_empty())
    };
    let inputs = if context.inputs.iter().any(has_news) {
        let is_paused = matches!(context.space, Space::Paused { .. });
        let row = |input: &InputLine| input_row(language, input, is_paused);
        context.inputs.iter().map(row).collect()
    } else {
        Vec::new()
    };
    let running = context.routing.as_ref().and_then(|health| {
        let (id, age) = health.running.as_ref()?;
        let age = words::age(language, now - *age, now);
        Some(RunningRouting {
            text: language.text_with("overview-routing-running", [("age", age)]),
            details: format!("/routings/{id}"),
        })
    });
    let page = Page::new(language, context);
    render(
        StatusCode::OK,
        &Overview {
            page,
            running,
            queues,
            inputs,
        },
    )
}

fn needs_attention(context: &Context) -> bool {
    context.is_invalid()
        || context.space != Space::Enough
        || context.snapshot.is_some()
        || context
            .routing
            .as_ref()
            .is_some_and(|health| matches!(health.activity, Activity::Stalled | Activity::Over))
        || context.queues.iter().any(QueueLine::needs_attention)
        || context
            .inputs
            .iter()
            .filter_map(|input| input.status.as_ref())
            .any(InputStatus::needs_attention)
}

fn input_row(language: Language, input: &InputLine, is_paused: bool) -> InputRow {
    let (state, is_problem) = input_state(language, input, is_paused);
    InputRow {
        label: input.label.clone(),
        state,
        is_problem,
        not_taken: input
            .status
            .as_ref()
            .and_then(|status| not_taken(language, status)),
    }
}

/// The state of an input in words, and whether it is a problem.
pub fn input_state(language: Language, input: &InputLine, is_paused: bool) -> (String, bool) {
    let (state, is_problem) = match &input.status {
        None => ("pending", false),
        Some(status) if status.unavailable.is_some() => ("unavailable", true),
        Some(status) if status.failed || status.not_taken.contains_key(&Reason::UnreadableName) => {
            ("error", true)
        }
        Some(status) if status.source_kept.is_some() => ("source-kept", true),
        Some(_) if is_paused => ("paused", true),
        Some(_) => ("available", false),
    };
    (language.text(&format!("input-status-{state}")), is_problem)
}

fn not_taken(language: Language, status: &InputStatus) -> Option<NotTaken> {
    if status.not_taken.is_empty() {
        return None;
    }
    let count = |key, count: u64| language.text_with(key, [("count", count)]);
    Some(NotTaken {
        total: count("input-not-taken", status.not_taken.values().sum()),
        reasons: status
            .not_taken
            .iter()
            .map(|(reason, files)| count(reason_key(*reason), *files))
            .collect(),
        needs_help: status
            .not_taken
            .keys()
            .any(|reason| !matches!(reason, Reason::Waiting | Reason::LowSpace)),
    })
}

fn reason_key(reason: Reason) -> &'static str {
    match reason {
        Reason::Waiting => "input-not-taken-waiting",
        Reason::LowSpace => "input-not-taken-low-space",
        Reason::PossiblyIncomplete => "input-not-taken-possibly-incomplete",
        Reason::Empty => "input-not-taken-zero-byte",
        Reason::Subfolder => "input-not-taken-subfolder",
        Reason::Ignored => "input-not-taken-ignored",
        Reason::UnreadableName => "input-not-taken-unreadable-name",
        Reason::Unreadable => "input-not-taken-unreadable",
    }
}
