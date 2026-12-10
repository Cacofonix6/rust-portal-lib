//! Server-rendered admin portals for axum services.
//!
//! A service describes its portal once with [`Portal`]: a title, a [`Nav`], and how visitors
//! are let in ([`NoAuth`], [`TrustedHeader`], or its own [`PortalAuth`]). The portal wraps the
//! service's own routes with the auth guard, a same-origin check, and the vendored assets.
//!
//! Askama resolves `{% extends %}` against the crate being compiled, so a service's templates
//! cannot extend a layout from this crate. Instead each page renders only its content, and
//! [`PortalCx::page`] wraps it in the portal's shell: the head, sidebar and breadcrumbs.
//!
//! Pages visitors see before they are let in, such as sign-in, go to
//! [`Portal::router_with_public`] and render with [`PortalCx::standalone`], which leaves out
//! the sidebar.
//!
//! Two ways to tell the user how something went:
//! - [`Notice`] sits in the page, next to the form it is about. Use it for problems the user
//!   fixes right there, like a missing field.
//! - [`Toast`] pops up in the corner, by way of htmx: info, success, warning or error. Use it
//!   for outcomes that have no place on the page, like a row that was just deleted, or a job
//!   that failed to start. Requests
//!   that fail outright (a 500, or no answer at all) get an error toast without the service
//!   doing anything.
//!
//! The shell works from a phone up. Below tablet width the sidebar becomes a sheet that a
//! round button by the thumb opens, and wide tables scroll inside their own box. A switch at
//! the foot of the sidebar picks the system, light or dark theme, remembered in the browser.
//!
//! Charts over time are drawn in the browser with uPlot, from JSON a handler returns as a
//! [`Chart`]. They zoom, refresh on a timer, and follow the theme.
//!
//! The portal is styled with Pico, so plain HTML looks right. A few classes cover what Pico
//! doesn't: `td.actions` for row buttons, `.num` for columns of figures, `.led` for status
//! lights, `.danger` for destructive buttons and `.muted` for secondary text. Give each portal
//! its own [`Cable`] colour with [`Portal::accent`], and add styles with
//! [`Portal::stylesheet`].

#![deny(missing_docs)]

mod assets;
mod auth;
mod cable;
mod chart;
mod context;
mod error;
mod middleware;
mod nav;
mod notice;
mod page;
mod portal;
mod shell;
mod toast;

pub use auth::{Account, NoAuth, Outcome, PortalAuth, RemoteUser, SignOut, TrustedHeader};
pub use cable::Cable;
pub use chart::{Chart, Series};
pub use context::PortalCx;
pub use error::PortalError;
pub use nav::Nav;
pub use notice::Notice;
pub use page::Page;
pub use portal::Portal;
pub use toast::Toast;
