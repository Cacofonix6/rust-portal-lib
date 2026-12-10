//! Server-rendered admin portals for axum services.
//!
//! A service describes its portal once with [`Portal`]: a title, a [`Nav`], and how visitors
//! are let in ([`NoAuth`], [`TrustedHeader`], or its own [`PortalAuth`]). The portal wraps the
//! service's own routes with the auth guard, a same-origin check, and the vendored assets.
//!
//! Askama resolves `{% extends %}` against the crate being compiled, so a service's templates
//! cannot extend a layout from this crate. Instead each page renders only its content, and
//! [`PortalCx::page`] wraps it in the portal's shell: the head, sidebar and breadcrumbs.

mod assets;
mod auth;
mod context;
mod error;
mod middleware;
mod nav;
mod notice;
mod page;
mod portal;
mod shell;

pub use auth::{NoAuth, Outcome, PortalAuth, RemoteUser, SignOut, TrustedHeader};
pub use context::PortalCx;
pub use error::PortalError;
pub use nav::Nav;
pub use notice::Notice;
pub use page::Page;
pub use portal::Portal;
