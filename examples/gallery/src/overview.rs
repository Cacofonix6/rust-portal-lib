use askama::Template;
use axum::response::Response;
use portal::{Page, PortalCx};

use crate::{CATALOGUE, Category};

#[derive(Template)]
#[template(path = "overview.html")]
struct Overview {
    catalogue: &'static [Category],
}

pub(crate) async fn page(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Overview"),
        Overview {
            catalogue: CATALOGUE,
        },
    )
}
