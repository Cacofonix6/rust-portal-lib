use axum::{
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

/// Rejects a state-changing request whose `Origin` names a different host than the request
/// was sent to. Browsers send `Origin` with every cross-origin POST, so a forged form from
/// another site is always caught; clients without a browser send none and are let through.
pub(crate) async fn same_origin(request: Request, next: Next) -> Response {
    if matches!(*request.method(), Method::GET | Method::HEAD) {
        return next.run(request).await;
    }

    let Some(origin) = request.headers().get(header::ORIGIN) else {
        return next.run(request).await;
    };

    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .or_else(|| {
            request
                .uri()
                .authority()
                .map(|authority| authority.as_str())
        });

    let origin_host = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.split_once("://"))
        .map(|(_, host)| host);

    if host.is_none() || origin_host != host {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(request).await
}
