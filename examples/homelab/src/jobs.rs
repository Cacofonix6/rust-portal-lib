use askama::Template;
use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use portal::{Notice, Page, PortalCx};
use serde::Deserialize;

use crate::AppState;

/// The section htmx swaps, by the `id` it targets.
const SECTION: &str = "jobs";

#[derive(Clone)]
pub(crate) struct Job {
    id: u64,
    name: String,
}

/// The page, and through `as_jobs()` the section alone.
#[derive(Template)]
#[template(path = "jobs.html", blocks = ["jobs"])]
struct Jobs {
    jobs: Vec<Job>,
    notice: Option<Notice>,
}

#[derive(Deserialize)]
pub(crate) struct NewJob {
    name: String,
}

pub(crate) async fn page(State(state): State<AppState>, cx: PortalCx) -> Response {
    render(&state, &cx, None).await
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
            render(&state, &cx, Some(notice)).await,
        )
            .into_response();
    }

    {
        let mut jobs = state.jobs.write().await;
        let id = jobs.iter().map(|job| job.id + 1).max().unwrap_or(1);

        jobs.push(Job {
            id,
            name: name.to_owned(),
        });
    }

    render(&state, &cx, Some(Notice::status(format!("Added {name}.")))).await
}

pub(crate) async fn delete(
    State(state): State<AppState>,
    cx: PortalCx,
    Path(id): Path<u64>,
) -> Response {
    state.jobs.write().await.retain(|job| job.id != id);

    render(&state, &cx, Some(Notice::status("Deleted."))).await
}

/// Renders only the section when htmx is swapping it, otherwise the page.
async fn render(state: &AppState, cx: &PortalCx, notice: Option<Notice>) -> Response {
    let body = Jobs {
        jobs: state.jobs.read().await.clone(),
        notice,
    };

    if cx.targets(SECTION) {
        cx.section(body.as_jobs())
    } else {
        cx.page(Page::new("Jobs").crumb("Work"), body)
    }
}
