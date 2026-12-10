use askama::Template;
use axum::{extract::State, response::Response};
use portal::{Page, PortalCx};

use crate::AppState;

#[derive(Template)]
#[template(path = "overview.html")]
struct Overview {
    services: Vec<Service>,
    jobs: usize,
}

struct Service {
    name: &'static str,
    url: &'static str,
    host: &'static str,

    /// `ok`, `warn` or `fail`, as the status light shows it.
    state: &'static str,
    status: &'static str,
}

pub(crate) async fn page(State(state): State<AppState>, cx: PortalCx) -> Response {
    let body = Overview {
        services: vec![
            Service {
                name: "Grafana",
                url: "https://grafana.example.com",
                host: "bastion",
                state: "ok",
                status: "Up",
            },
            Service {
                name: "Woodpecker",
                url: "https://ci.example.com",
                host: "forge",
                state: "warn",
                status: "2 agents offline",
            },
            Service {
                name: "Jellyfin",
                url: "https://media.example.com",
                host: "nas",
                state: "fail",
                status: "Down since 06:40",
            },
        ],
        jobs: state.jobs.read().await.len(),
    };

    cx.page(Page::new("Overview"), body)
}
