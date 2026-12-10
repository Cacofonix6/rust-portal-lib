//! A demo homelab portal. Run it with `cargo run -p homelab-example`, then open
//! <http://127.0.0.1:3000>.
//!
//! It signs everyone in as a sample user, so the account menu shows. Set `PORTAL_AUTH` to
//! change that:
//! - `none` lets everyone in without an account, as `NoAuth` does.
//! - `authelia` trusts Authelia's headers; try it with
//!   `curl -H 'Remote-User: gus' -H 'Remote-Name: Gus' 127.0.0.1:3000`.

mod demo_auth;
mod jobs;
mod notifications;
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
        .route(
            "/notifications",
            get(notifications::page).post(notifications::send),
        )
        .route("/notifications/fail", post(notifications::fail))
        .with_state(AppState::default());

    let portal = Portal::new("Homelab").nav(
        Nav::new()
            .link("Overview", "/")
            .group("Work", [("Jobs", "/jobs")])
            .group("Demo", [("Notifications", "/notifications")]),
    );

    let app = match std::env::var("PORTAL_AUTH").as_deref() {
        Ok("authelia") => portal
            .auth(TrustedHeader::authelia().sign_out_url("https://auth.example.com/logout"))
            .router(pages),
        Ok("none") => portal.router(pages),
        _ => portal.auth(demo_auth::DemoAuth).router(pages),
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
