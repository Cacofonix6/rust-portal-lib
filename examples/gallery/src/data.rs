use anyhow::anyhow;
use askama::Template;
use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use portal::{Notice, Page, PortalCx, PortalError, Toast};
use serde::Deserialize;

use crate::AppState;

const TABLE_CODE: &str = r#"<table>
  <thead>
    <tr>
      <th>Host</th>
      <th>Role</th>
      <th class="num">CPU</th>
      <th>Status</th>
      <th><span hidden>Actions</span></th>
    </tr>
  </thead>

  <tbody>
    {% for host in hosts %}
    <tr>
      <td>{{ host.name }}</td>
      <td class="muted">{{ host.role }}</td>
      <td class="num">{{ host.cpu }}%</td>
      <td><span class="led" data-state="{{ host.state }}">{{ host.status }}</span></td>
      <td class="actions">
        <form method="post" action="/hosts/{{ host.name }}/restart" hx-post="/hosts/{{ host.name }}/restart">
          <button type="submit" class="secondary outline">Restart</button>
        </form>
      </td>
    </tr>
    {% else %}
    <tr>
      <td colspan="5" class="muted">No hosts yet. Add one from Settings.</td>
    </tr>
    {% endfor %}
  </tbody>
</table>"#;

const SECTION_TEMPLATE: &str = r##"<p>Text outside the block is only in the full page.</p>

{% block jobs %}
<section id="jobs">
  {% if let Some(notice) = notice %}{{ notice }}{% endif %}

  <form method="post" action="/jobs" hx-post="/jobs" hx-target="#jobs" hx-swap="outerHTML">
    …
  </form>

  <table>…</table>
</section>
{% endblock %}"##;

const SECTION_RUST: &str = r#"#[derive(Template)]
#[template(path = "jobs.html", blocks = ["jobs"])]
struct Jobs { jobs: Vec<Job>, notice: Option<Notice> }

async fn render(state: &AppState, cx: &PortalCx, notice: Option<Notice>) -> Response {
    let body = Jobs { jobs: state.jobs().await, notice };

    // The id htmx targets, the section's id, and this name must match.
    if cx.targets("jobs") {
        cx.section(body.as_jobs())
    } else {
        cx.page(Page::new("Jobs"), body)
    }
}"#;

/// A host in the sample table.
struct Host {
    name: &'static str,
    role: &'static str,
    cpu: u8,
    memory: &'static str,
    uptime: &'static str,

    /// `ok`, `info`, `warn` or `fail`, as the status light shows it.
    state: &'static str,
    status: &'static str,
}

const HOSTS: &[Host] = &[
    Host {
        name: "bastion",
        role: "Auth proxy",
        cpu: 4,
        memory: "0.6 GB",
        uptime: "41 days",
        state: "ok",
        status: "Up",
    },
    Host {
        name: "forge",
        role: "CI runners",
        cpu: 87,
        memory: "11.2 GB",
        uptime: "6 days",
        state: "warn",
        status: "2 agents offline",
    },
    Host {
        name: "nas",
        role: "Storage",
        cpu: 12,
        memory: "3.9 GB",
        uptime: "102 days",
        state: "info",
        status: "Scrubbing",
    },
    Host {
        name: "media",
        role: "Jellyfin",
        cpu: 0,
        memory: "0 GB",
        uptime: "",
        state: "fail",
        status: "Down since 06:40",
    },
];

#[derive(Template)]
#[template(path = "data/tables.html")]
struct Tables {
    hosts: &'static [Host],
    table_code: &'static str,
}

pub(crate) async fn tables(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Tables").crumb("Data"),
        Tables {
            hosts: HOSTS,
            table_code: TABLE_CODE,
        },
    )
}

/// Pretends to restart a host; the page doesn't change, so the answer is only a toast.
pub(crate) async fn restart(Path(host): Path<String>) -> Toast {
    if HOSTS.iter().any(|known| known.name == host) {
        Toast::info(format!("Restarting {host}. It takes about a minute."))
    } else {
        Toast::error(format!("There's no host called {host}. Reload the page."))
    }
}

/// A job in the live sections example.
#[derive(Clone)]
pub(crate) struct Job {
    id: u64,
    name: String,
}

/// The live sections page, and through `as_jobs()` the section alone.
#[derive(Template)]
#[template(path = "data/live_sections.html", blocks = ["jobs"])]
struct LiveSections {
    jobs: Vec<Job>,
    notice: Option<Notice>,
    section_template: &'static str,
    section_rust: &'static str,
}

#[derive(Deserialize)]
pub(crate) struct NewJob {
    name: String,
}

pub(crate) async fn live_sections(State(state): State<AppState>, cx: PortalCx) -> Response {
    render_jobs(&state, &cx, None).await
}

pub(crate) async fn create(
    State(state): State<AppState>,
    cx: PortalCx,
    Form(form): Form<NewJob>,
) -> Response {
    let name = form.name.trim();

    if name.is_empty() {
        let notice = Notice::alert("Give the job a name.");

        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            render_jobs(&state, &cx, Some(notice)).await,
        )
            .into_response();
    }

    {
        let mut jobs = state.jobs.write().await;

        if jobs.iter().any(|job| job.name == name) {
            drop(jobs);

            let toast = Toast::error(format!(
                "There's already a job called {name}. Pick another name."
            ));

            return (toast, render_jobs(&state, &cx, None).await).into_response();
        }

        let id = jobs.iter().map(|job| job.id + 1).max().unwrap_or(1);

        jobs.push(Job {
            id,
            name: name.to_owned(),
        });
    }

    render_jobs(&state, &cx, Some(Notice::status(format!("Added {name}.")))).await
}

/// Starts a job. Nothing on the page changes, so the answer is only a toast. A job with
/// "fail" in its name fails, to show what an unexpected error looks like.
pub(crate) async fn run(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Toast, PortalError> {
    let jobs = state.jobs.read().await;

    let Some(job) = jobs.iter().find(|job| job.id == id) else {
        return Ok(Toast::error(
            "That job no longer exists. Reload the page to see the current list.",
        ));
    };

    if job.name.to_lowercase().contains("fail") {
        return Err(anyhow!("job {} exited with status 1", job.name).into());
    }

    Ok(Toast::success(format!("Started {}.", job.name)))
}

pub(crate) async fn delete(
    State(state): State<AppState>,
    cx: PortalCx,
    Path(id): Path<u64>,
) -> Response {
    let removed = {
        let mut jobs = state.jobs.write().await;
        let index = jobs.iter().position(|job| job.id == id);

        index.map(|index| jobs.remove(index))
    };

    let toast = match removed {
        Some(job) => Toast::success(format!("Deleted {}.", job.name)),
        None => Toast::error("That job was already deleted."),
    };

    (toast, render_jobs(&state, &cx, None).await).into_response()
}

/// Renders only the section when htmx is swapping it, otherwise the page.
async fn render_jobs(state: &AppState, cx: &PortalCx, notice: Option<Notice>) -> Response {
    let body = LiveSections {
        jobs: state.jobs.read().await.clone(),
        notice,
        section_template: SECTION_TEMPLATE,
        section_rust: SECTION_RUST,
    };

    if cx.targets("jobs") {
        cx.section(body.as_jobs())
    } else {
        cx.page(Page::new("Live sections").crumb("Data"), body)
    }
}
