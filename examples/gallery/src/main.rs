//! A gallery of every portal component, working, with the code to use it. Run it with
//! `cargo run -p portal-gallery`, then open <http://127.0.0.1:3000>.
//!
//! It signs everyone in as a sample user, so the account menu shows. Set `PORTAL_AUTH` to
//! change that:
//! - `none` lets everyone in without an account, as `NoAuth` does.
//! - `authelia` trusts Authelia's headers; try it with
//!   `curl -H 'Remote-User: gus' -H 'Remote-Name: Gus' 127.0.0.1:3000`.
//!
//! Set `PORTAL_ADDR` to listen somewhere else, such as a Tailscale address:
//! `PORTAL_ADDR=100.x.y.z:3000`.

mod charts;
mod data;
mod demo_auth;
mod feedback;
mod forms;
mod layout;
mod overview;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Router,
    routing::{get, post},
};
use portal::{Nav, Portal, TrustedHeader};
use tokio::{net::TcpListener, sync::RwLock};

/// A page of the gallery.
pub(crate) struct Entry {
    pub(crate) label: &'static str,
    pub(crate) href: &'static str,

    /// What the page shows, for the overview.
    pub(crate) about: &'static str,
}

/// A group of pages in the nav and the overview.
pub(crate) struct Category {
    pub(crate) name: &'static str,
    pub(crate) entries: &'static [Entry],
}

/// Every page, by category. The nav and the overview are both built from it.
pub(crate) const CATALOGUE: &[Category] = &[
    Category {
        name: "Feedback",
        entries: &[
            Entry {
                label: "Notifications",
                href: "/feedback/notifications",
                about: "Toasts in the corner after an action: info, success, warning and error.",
            },
            Entry {
                label: "Notices",
                href: "/feedback/notices",
                about: "A line beside a form, about what was just submitted.",
            },
            Entry {
                label: "Status lights",
                href: "/feedback/status-lights",
                about: "A coloured dot and a word for the state of something.",
            },
        ],
    },
    Category {
        name: "Data",
        entries: &[
            Entry {
                label: "Tables",
                href: "/data/tables",
                about: "Rows to scan, with figures lined up and row actions on the right.",
            },
            Entry {
                label: "Live sections",
                href: "/data/live-sections",
                about: "Part of a page that htmx swaps in place when a form in it posts.",
            },
            Entry {
                label: "Charts",
                href: "/data/charts",
                about: "Values over time, drawn with uPlot: zoom, live refresh and a read-out.",
            },
        ],
    },
    Category {
        name: "Forms",
        entries: &[
            Entry {
                label: "Buttons",
                href: "/forms/buttons",
                about: "Primary, secondary and destructive actions, alone or grouped.",
            },
            Entry {
                label: "Inputs",
                href: "/forms/inputs",
                about: "Text, choices, switches and how a field shows it is wrong.",
            },
        ],
    },
    Category {
        name: "Layout",
        entries: &[
            Entry {
                label: "Page header",
                href: "/layout/page-header",
                about: "The heading at the top of each page and the breadcrumbs above it.",
            },
            Entry {
                label: "Account menu",
                href: "/layout/account-menu",
                about: "The avatar in the top corner, and how an auth backend fills it.",
            },
            Entry {
                label: "Standalone pages",
                href: "/layout/standalone",
                about: "Pages outside the portal, such as sign-in, without the sidebar.",
            },
        ],
    },
];

/// The gallery's state: the live sections example keeps its jobs here, in memory.
#[derive(Clone, Default)]
struct AppState {
    jobs: Arc<RwLock<Vec<data::Job>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let pages = Router::new()
        .route("/", get(overview::page))
        .route(
            "/feedback/notifications",
            get(feedback::notifications).post(feedback::send),
        )
        .route("/feedback/notifications/fail", post(feedback::fail))
        .route(
            "/feedback/notices",
            get(feedback::notices).post(feedback::check),
        )
        .route("/feedback/status-lights", get(feedback::status_lights))
        .route("/data/tables", get(data::tables))
        .route("/data/tables/{host}/restart", post(data::restart))
        .route(
            "/data/live-sections",
            get(data::live_sections).post(data::create),
        )
        .route("/data/charts", get(charts::page))
        .route("/data/charts/cpu.json", get(charts::cpu))
        .route("/data/charts/memory.json", get(charts::memory))
        .route("/data/charts/requests.json", get(charts::requests))
        .route("/data/live-sections/{id}/run", post(data::run))
        .route("/data/live-sections/{id}/delete", post(data::delete))
        .route("/forms/buttons", get(forms::buttons).post(forms::press))
        .route("/forms/inputs", get(forms::inputs).post(forms::save))
        .route("/layout/page-header", get(layout::page_header))
        .route("/layout/account-menu", get(layout::account_menu))
        .route("/layout/standalone", get(layout::standalone))
        .with_state(AppState::default());

    let public = Router::new().route("/sign-in", get(layout::sign_in).post(layout::check_sign_in));

    let nav = CATALOGUE
        .iter()
        .fold(Nav::new().link("Overview", "/"), |nav, category| {
            nav.group(
                category.name,
                category
                    .entries
                    .iter()
                    .map(|entry| (entry.label, entry.href)),
            )
        });

    let portal = Portal::new("Portal gallery")
        .charts()
        .nav(nav)
        .stylesheet("gallery.css", include_str!("../assets/gallery.css"));

    let app = match std::env::var("PORTAL_AUTH").as_deref() {
        Ok("authelia") => portal
            .auth(TrustedHeader::authelia().sign_out_url("https://auth.example.com/logout"))
            .router_with_public(pages, public),
        Ok("none") => portal.router_with_public(pages, public),
        _ => portal
            .auth(demo_auth::DemoAuth)
            .router_with_public(pages, public),
    };

    let addr = std::env::var("PORTAL_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = TcpListener::bind(&addr).await?;
    println!("Serving the gallery on http://{}", listener.local_addr()?);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
