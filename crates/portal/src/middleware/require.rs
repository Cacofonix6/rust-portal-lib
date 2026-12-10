use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use crate::{
    auth::{Outcome, PortalAuth},
    context::Viewer,
    error::PortalError,
    toast::Toast,
};

/// What the guard needs: the portal's auth, and its base path for redirects.
pub(crate) struct Guard<A> {
    pub(crate) auth: Arc<A>,
    pub(crate) base: Arc<str>,
}

impl<A> Clone for Guard<A> {
    fn clone(&self) -> Self {
        Self {
            auth: self.auth.clone(),
            base: self.base.clone(),
        }
    }
}

/// Lets a request through only when the portal's auth allows it, adding the user to the
/// request for the handler and the name the shell shows.
pub(crate) async fn require<A: PortalAuth>(
    State(guard): State<Guard<A>>,
    request: Request,
    next: Next,
) -> Response {
    let (mut parts, body) = request.into_parts();

    match guard.auth.authenticate(&parts).await {
        Ok(Outcome::Allow(user)) => {
            parts.extensions.insert(Viewer(A::display_name(&user)));
            parts.extensions.insert(user);

            next.run(Request::from_parts(parts, body)).await
        }

        Ok(Outcome::Redirect(path)) => {
            let location = format!("{}{path}", guard.base);

            // htmx follows a plain redirect inside its request and would swap the page it lands
            // on into the target, so it is told to load the page in full instead.
            if parts.headers.contains_key("hx-request") {
                match HeaderValue::try_from(location) {
                    Ok(location) => {
                        (StatusCode::NO_CONTENT, [("hx-redirect", location)]).into_response()
                    }
                    Err(failure) => PortalError::from(failure).into_response(),
                }
            } else {
                Redirect::to(&location).into_response()
            }
        }

        Ok(Outcome::Deny(status)) => {
            // htmx would swap the empty refusal into its target, blanking that part of the
            // page, so it is told to swap nothing and to say why instead.
            if parts.headers.contains_key("hx-request") {
                (
                    status,
                    [("hx-reswap", "none")],
                    Toast::error(refusal(status)),
                    (),
                )
                    .into_response()
            } else {
                status.into_response()
            }
        }

        Err(failure) => PortalError::from(failure).into_response(),
    }
}

/// What a toast says when the guard refuses an htmx request.
fn refusal(status: StatusCode) -> &'static str {
    match status {
        StatusCode::UNAUTHORIZED => "You're signed out. Reload the page to sign in again.",
        StatusCode::FORBIDDEN => "Your account doesn't have access to this portal.",
        _ => "The portal refused that request. Reload the page and try again.",
    }
}
