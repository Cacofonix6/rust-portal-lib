mod none;
mod trusted_header;

use std::future::Future;

use axum::http::{StatusCode, request::Parts};

pub use none::NoAuth;
pub use trusted_header::{RemoteUser, TrustedHeader};

/// Decides who may see a portal's pages.
///
/// The guard runs it before every page. An allowed user is added to the request's extensions,
/// so a handler can take it with `Extension<A::User>`.
pub trait PortalAuth: Send + Sync + 'static {
    /// Whoever the request was let in as.
    type User: Clone + Send + Sync + 'static;

    /// Decides whether the request may see the page.
    fn authenticate(
        &self,
        request: &Parts,
    ) -> impl Future<Output = anyhow::Result<Outcome<Self::User>>> + Send;

    /// The name the sidebar shows for `user`, if any.
    fn display_name(user: &Self::User) -> Option<String> {
        let _ = user;

        None
    }

    /// How the sidebar offers to sign out, if it does.
    fn sign_out(&self) -> Option<SignOut> {
        None
    }
}

/// What the guard does with a request.
pub enum Outcome<U> {
    /// Let the request through as this user.
    Allow(U),

    /// Send the browser to this path within the portal, such as a sign-in page.
    Redirect(String),

    /// Refuse the request with this status.
    Deny(StatusCode),
}

/// The sidebar's way to sign out.
#[derive(Clone)]
pub enum SignOut {
    /// A form that posts to this path within the portal.
    Post(String),

    /// A link to this URL, such as an auth proxy's logout page.
    Link(String),
}
