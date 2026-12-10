use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tracing::error;

/// Any failure a portal handler cannot recover from. It is logged in full and answered with a
/// bare 500, so no internal detail reaches the browser.
///
/// Any error converts into it, so handlers can return `Result<Response, PortalError>` and use
/// `?` throughout.
#[derive(Debug)]
pub struct PortalError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for PortalError {
    fn from(failure: E) -> Self {
        Self(failure.into())
    }
}

impl IntoResponse for PortalError {
    fn into_response(self) -> Response {
        error!(failure = format!("{:#}", self.0), "portal request failed");

        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}
