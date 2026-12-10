use askama::Template;

use crate::{auth::Account, nav::GroupView, page::Page, portal::Shared};

/// The frame around every portal page: the head with the assets, the sidebar, and the header
/// with the breadcrumbs and heading. The page's content is rendered first and placed inside.
#[derive(Template)]
#[template(path = "shell.html")]
pub(crate) struct Shell<'a> {
    pub(crate) shared: &'a Shared,
    pub(crate) page: &'a Page,
    pub(crate) nav: Vec<GroupView<'a>>,
    pub(crate) account: Option<&'a Account>,

    /// The avatar's letters; empty when there is no account to take them from.
    pub(crate) initials: String,
    pub(crate) body: &'a str,
}

/// The frame around a page outside the portal, such as sign-in: the portal's name and styles,
/// without the sidebar or the account menu.
#[derive(Template)]
#[template(path = "standalone.html")]
pub(crate) struct Standalone<'a> {
    pub(crate) shared: &'a Shared,
    pub(crate) page: &'a Page,
    pub(crate) body: &'a str,
}
