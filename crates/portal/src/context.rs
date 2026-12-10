use std::sync::Arc;

use anyhow::anyhow;
use askama::Template;
use axum::{
    extract::FromRequestParts,
    http::{HeaderValue, header, request::Parts},
    response::{Html, IntoResponse, Response},
};

use crate::{
    auth::Account,
    error::PortalError,
    page::Page,
    portal::Shared,
    shell::{Shell, Standalone},
};

/// Whoever the guard let in, as the account menu shows them.
#[derive(Clone)]
pub(crate) struct Viewer(pub(crate) Option<Account>);

/// The portal as one request sees it. Take it in a handler to render pages and htmx sections.
///
/// It is only available on routes given to [`Portal::router`](crate::Portal::router).
pub struct PortalCx {
    shared: Arc<Shared>,
    path: String,
    target: Option<String>,
    viewer: Option<Account>,
}

impl<S: Send + Sync> FromRequestParts<S> for PortalCx {
    type Rejection = PortalError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, PortalError> {
        let shared = parts
            .extensions
            .get::<Arc<Shared>>()
            .cloned()
            .ok_or_else(|| anyhow!("PortalCx was taken on a route outside Portal::router"))?;

        let target = parts
            .headers
            .get("hx-target")
            .and_then(|target| target.to_str().ok())
            .map(str::to_owned);

        let viewer = parts
            .extensions
            .get::<Viewer>()
            .and_then(|viewer| viewer.0.clone());

        Ok(Self {
            shared,
            path: parts.uri.path().to_owned(),
            target,
            viewer,
        })
    }
}

impl PortalCx {
    /// Renders `body` as a full page inside the portal's shell.
    pub fn page(&self, page: Page, body: impl Template) -> Response {
        let path = page.nav.as_deref().unwrap_or(&self.path);

        let shell = |body: &str| {
            Shell {
                shared: &self.shared,
                page: &page,
                nav: self.shared.nav.view(&self.shared.base, path),
                account: self.viewer.as_ref(),
                initials: self
                    .viewer
                    .as_ref()
                    .map(Account::initials)
                    .unwrap_or_default(),
                body,
            }
            .render()
        };

        match body.render().and_then(|body| shell(&body)) {
            Ok(html) => html_response(html),
            Err(failure) => PortalError::from(failure).into_response(),
        }
    }

    /// Renders `body` as a full page on its own, with the portal's name and styles but no
    /// sidebar or account menu. For pages a visitor sees before they are let in, such as
    /// sign-in; see [`Portal::router_with_public`](crate::Portal::router_with_public).
    ///
    /// The page's breadcrumbs are not shown.
    pub fn standalone(&self, page: Page, body: impl Template) -> Response {
        let standalone = |body: &str| {
            Standalone {
                shared: &self.shared,
                page: &page,
                body,
            }
            .render()
        };

        match body.render().and_then(|body| standalone(&body)) {
            Ok(html) => html_response(html),
            Err(failure) => PortalError::from(failure).into_response(),
        }
    }

    /// Renders `body` alone, for htmx to swap into the page.
    pub fn section(&self, body: impl Template) -> Response {
        match body.render() {
            Ok(html) => html_response(html),
            Err(failure) => PortalError::from(failure).into_response(),
        }
    }

    /// Whether htmx is swapping the element with this `id`, so only that section should be
    /// rendered.
    pub fn targets(&self, id: &str) -> bool {
        self.target.as_deref() == Some(id)
    }

    /// The URL of `path` within the portal, under its base path. For links and form actions
    /// in templates, when the portal is nested.
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.shared.base)
    }

    /// The request's path within the portal.
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// An HTML response that tells caches it differs by the htmx target, since a page and its
/// section share a URL.
fn html_response(html: String) -> Response {
    let mut response = Html(html).into_response();

    response
        .headers_mut()
        .insert(header::VARY, HeaderValue::from_static("HX-Target"));

    response
}
