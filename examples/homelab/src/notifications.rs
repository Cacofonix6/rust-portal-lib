use anyhow::anyhow;
use askama::Template;
use axum::{
    Form,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use portal::{Page, PortalCx, PortalError, Toast};
use serde::Deserialize;

const INFO: &str = "Backups run nightly at 02:00.";
const SUCCESS: &str = "Saved the backup schedule.";
const WARNING: &str = "The NAS is 91% full. Prune old snapshots soon.";
const ERROR: &str = "Couldn't reach the NAS. Check that it's powered on, then try again.";

#[derive(Template)]
#[template(path = "notifications.html")]
struct Notifications;

/// The button pressed names the kind; the message is optional.
#[derive(Deserialize)]
pub(crate) struct SendForm {
    kind: String,

    #[serde(default)]
    message: String,
}

pub(crate) async fn page(cx: PortalCx) -> Response {
    cx.page(Page::new("Notifications").crumb("Demo"), Notifications)
}

/// Sends a toast of the kind asked for, with the message given or a sample one.
pub(crate) async fn send(Form(form): Form<SendForm>) -> Response {
    let custom = form.message.trim();
    let message = |sample: &str| {
        if custom.is_empty() {
            sample.to_owned()
        } else {
            custom.to_owned()
        }
    };

    match form.kind.as_str() {
        "info" => Toast::info(message(INFO)).into_response(),
        "success" => Toast::success(message(SUCCESS)).into_response(),
        "warning" => Toast::warning(message(WARNING)).into_response(),
        "error" => Toast::error(message(ERROR)).into_response(),
        "all" => (
            StatusCode::NO_CONTENT,
            Toast::info(message(INFO)),
            Toast::success(message(SUCCESS)),
            Toast::warning(message(WARNING)),
            Toast::error(message(ERROR)),
            (),
        )
            .into_response(),
        other => {
            Toast::error(format!("There's no {other:?} kind of notification.")).into_response()
        }
    }
}

/// Fails on purpose, to show the error toast the portal adds when a request fails outright.
pub(crate) async fn fail() -> Result<Response, PortalError> {
    Err(anyhow!("the demo asked for a server error").into())
}
