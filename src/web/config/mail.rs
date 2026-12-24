//! What the mail server needs beside the settings: its password, which no revision holds,
//! and a test email.

use axum::Form;
use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;

use super::{Administrator, Outcome};
use crate::alerts::{self, Test};
use crate::i18n::Language;
use crate::store::{Error, MailFailure};
use crate::web::Server;
use crate::web::page::{Failure, blocking};
use crate::web::routing::go_to;

/// Longest password, in bytes.
const LONGEST_PASSWORD: usize = 1024;

#[derive(Deserialize)]
pub struct PasswordForm {
    password: Option<String>,
    /// `remove` on the button that removes the password.
    change: Option<String>,
}

/// Stores, replaces or removes the password of the mail server. The answer never repeats it.
pub async fn set_password(
    language: Language,
    Administrator(actor): Administrator,
    State(server): State<Server>,
    Form(form): Form<PasswordForm>,
) -> Result<Response, Failure> {
    blocking(language, move || {
        let password = form.password.unwrap_or_default();
        let notice = if form.change.as_deref() == Some("remove") {
            server.store.remove_mail_password()?;
            "password-removed"
        } else if password.is_empty() {
            "password-empty"
        } else if password.len() > LONGEST_PASSWORD {
            "password-too-long"
        } else {
            server.store.set_mail_password(&password, &actor)?;
            "password-set"
        };
        Ok::<_, Error>(to_settings(notice))
    })
    .await
}

/// Sends a test email with the saved settings, and tells on the settings page whether the
/// mail server accepted it.
pub async fn send_test(
    language: Language,
    _: Administrator,
    State(server): State<Server>,
) -> Result<Response, Failure> {
    blocking(language, move || {
        let notice = match alerts::send_test(&server.store)? {
            Test::Sent => "test-sent".to_owned(),
            Test::NoServer => "test-no-server".to_owned(),
            Test::Failed(failure) => format!("test-{}", dashed(failure)),
        };
        Ok::<_, Error>(to_settings(&notice))
    })
    .await
}

fn to_settings(notice: &str) -> Response {
    go_to(&format!("/config/settings?notice={notice}"))
}

fn dashed(failure: MailFailure) -> String {
    failure.as_str().replace('_', "-")
}

/// What the settings page tells after a change of the password or a test email.
pub fn outcome(language: Language, notice: &str) -> Outcome {
    let text = |key: &str| language.text(&format!("mail-{key}"));
    let problem = |text: String| Outcome::Problem { text, reload: None };
    match notice {
        "password-set" | "password-removed" | "test-sent" => Outcome::done(text(notice)),
        "password-empty" | "password-too-long" | "test-no-server" => problem(text(notice)),
        _ => {
            let mut failures = MailFailure::ALL.into_iter();
            let failure = failures.find(|it| notice == format!("test-{}", dashed(*it)));
            match failure {
                Some(failure) => {
                    let reason = text(&format!("failure-{}", dashed(failure)));
                    problem(language.text_with("mail-test-failed", [("reason", reason)]))
                }
                None => Outcome::None,
            }
        }
    }
}
