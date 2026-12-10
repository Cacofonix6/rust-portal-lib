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
}

pub(crate) async fn page(State(state): State<AppState>, cx: PortalCx) -> Response {
    let body = Overview {
        services: vec![
            Service {
                name: "Grafana",
                url: "https://grafana.example.com",
            },
            Service {
                name: "Woodpecker",
                url: "https://ci.example.com",
            },
        ],
        jobs: state.jobs.read().await.len(),
    };

    cx.page(Page::new("Overview"), body)
}
