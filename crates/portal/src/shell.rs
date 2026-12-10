use askama::Template;

use crate::{nav::GroupView, page::Page, portal::Shared};

/// The frame around every portal page: the head with the assets, the sidebar, and the header
/// with the breadcrumbs and heading. The page's content is rendered first and placed inside.
#[derive(Template)]
#[template(path = "shell.html")]
pub(crate) struct Shell<'a> {
    pub(crate) shared: &'a Shared,
    pub(crate) page: &'a Page,
    pub(crate) nav: Vec<GroupView<'a>>,
    pub(crate) viewer: Option<&'a str>,
    pub(crate) body: &'a str,
}
