use anyhow::anyhow;
use askama::Template;
use axum::{
    Form,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use portal::{Notice, Page, PortalCx, PortalError, Toast};
use serde::Deserialize;

const INFO: &str = "Backups run nightly at 02:00.";
const SUCCESS: &str = "Saved the backup schedule.";
const WARNING: &str = "The NAS is 91% full. Prune old snapshots soon.";
const ERROR: &str = "Couldn't reach the NAS. Check that it's powered on, then try again.";

const TOAST_CODE: &str = r#"// Alone, a toast answers 204: htmx shows it and swaps nothing.
async fn run(Path(id): Path<u64>) -> Toast {
    Toast::success("Started the backup.")
}

// With a section, it comes along with the swap.
(Toast::info("Restarting nas."), cx.section(body.as_hosts()))

Toast::info("…")     // worth knowing; goes after 5 seconds
Toast::success("…")  // it worked; goes after 5 seconds
Toast::warning("…")  // worked, but needs attention; goes after 8 seconds
Toast::error("…")    // what went wrong and what to do; stays until dismissed"#;

const NOTICE_TEMPLATE: &str = r##"{% block check %}
<section id="check">
  {% if let Some(notice) = notice %}
  {{ notice }}
  {% endif %}

  <form method="post" action="/hosts" hx-post="/hosts" hx-target="#check" hx-swap="outerHTML">
    …
  </form>
</section>
{% endblock %}"##;

const NOTICE_RUST: &str = r#"#[derive(Template)]
#[template(path = "hosts.html", blocks = ["check"])]
struct Hosts { hostname: String, notice: Option<Notice> }

let notice = if valid(&hostname) {
    Notice::status(format!("Added {hostname}."))
} else {
    Notice::alert("Hostnames use lowercase letters, digits and hyphens.")
};

cx.section(Hosts { hostname, notice: Some(notice) }.as_check())"#;

const LED_CODE: &str = r#"<span class="led" data-state="ok">Up</span>
<span class="led" data-state="info">Updating</span>
<span class="led" data-state="warn">2 agents offline</span>
<span class="led" data-state="fail">Down since 06:40</span>
<span class="led">Stopped</span>"#;

#[derive(Template)]
#[template(path = "feedback/notifications.html")]
struct Notifications {
    toast_code: &'static str,
}

pub(crate) async fn notifications(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Notifications").crumb("Feedback"),
        Notifications {
            toast_code: TOAST_CODE,
        },
    )
}

/// The button pressed names the kind; the message is optional.
#[derive(Deserialize)]
pub(crate) struct SendForm {
    kind: String,

    #[serde(default)]
    message: String,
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
    Err(anyhow!("the gallery asked for a server error").into())
}

/// The notices page, and through `as_check()` its form section alone.
#[derive(Template)]
#[template(path = "feedback/notices.html", blocks = ["check"])]
struct Notices {
    hostname: String,
    notice: Option<Notice>,

    /// Whether the hostname was refused, so the field is marked wrong.
    invalid: bool,
    notice_template: &'static str,
    notice_rust: &'static str,
}

#[derive(Deserialize)]
pub(crate) struct CheckForm {
    hostname: String,
}

pub(crate) async fn notices(cx: PortalCx) -> Response {
    render_notices(&cx, String::new(), None, false)
}

/// Checks the hostname and says how it went beside the form.
pub(crate) async fn check(cx: PortalCx, Form(form): Form<CheckForm>) -> Response {
    let hostname = form.hostname.trim().to_owned();

    let valid = !hostname.is_empty()
        && hostname.len() <= 63
        && !hostname.starts_with('-')
        && !hostname.ends_with('-')
        && hostname
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    if valid {
        let notice = Notice::status(format!("Added {hostname}."));

        render_notices(&cx, String::new(), Some(notice), false)
    } else {
        let notice = Notice::alert(
            "Hostnames use lowercase letters, digits and hyphens, and can't start or end with a hyphen.",
        );

        let page = render_notices(&cx, hostname, Some(notice), true);

        (StatusCode::UNPROCESSABLE_ENTITY, page).into_response()
    }
}

fn render_notices(
    cx: &PortalCx,
    hostname: String,
    notice: Option<Notice>,
    invalid: bool,
) -> Response {
    let body = Notices {
        hostname,
        notice,
        invalid,
        notice_template: NOTICE_TEMPLATE,
        notice_rust: NOTICE_RUST,
    };

    if cx.targets("check") {
        cx.section(body.as_check())
    } else {
        cx.page(Page::new("Notices").crumb("Feedback"), body)
    }
}

#[derive(Template)]
#[template(path = "feedback/status_lights.html")]
struct StatusLights {
    led_code: &'static str,
}

pub(crate) async fn status_lights(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Status lights").crumb("Feedback"),
        StatusLights { led_code: LED_CODE },
    )
}
