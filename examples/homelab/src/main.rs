//! A demo homelab portal. Run it with `cargo run -p homelab-example`, then open
//! <http://127.0.0.1:3000>.
//!
//! With `PORTAL_AUTH=authelia` it trusts Authelia's headers instead of letting everyone in;
//! try it with `curl -H 'Remote-User: gus' -H 'Remote-Name: Gus' 127.0.0.1:3000`.

mod jobs;
mod overview;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Router,
    routing::{get, post},
};
use portal::{Nav, Portal, TrustedHeader};
use tokio::{net::TcpListener, sync::RwLock};

/// The demo's state: a list of jobs, kept in memory.
#[derive(Clone, Default)]
struct AppState {
    jobs: Arc<RwLock<Vec<jobs::Job>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let pages = Router::new()
        .route("/", get(overview::page))
        .route("/jobs", get(jobs::page).post(jobs::create))
        .route("/jobs/{id}/run", post(jobs::run))
        .route("/jobs/{id}/delete", post(jobs::delete))
        .with_state(AppState::default());

    let portal = Portal::new("Homelab").nav(
        Nav::new()
            .link("Overview", "/")
            .group("Work", [("Jobs", "/jobs")]),
    );

    let app = match std::env::var("PORTAL_AUTH").as_deref() {
        Ok("authelia") => portal
            .auth(TrustedHeader::authelia().sign_out_url("https://auth.example.com/logout"))
            .router(pages),
        _ => portal.router(pages),
    };

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Serving the portal on http://{}", listener.local_addr()?);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
