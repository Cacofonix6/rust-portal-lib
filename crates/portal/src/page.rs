/// What the shell shows around a page's content: its heading, the breadcrumbs before it, and
/// the document title.
#[derive(Clone)]
pub struct Page {
    pub(crate) heading: String,
    pub(crate) crumbs: Vec<Crumb>,

    /// The nav link to mark as current, when it isn't the one the path falls under.
    pub(crate) nav: Option<String>,
}

#[derive(Clone)]
pub(crate) struct Crumb {
    pub(crate) label: String,

    /// Relative to the portal, like nav hrefs.
    pub(crate) href: Option<String>,
}

impl Page {
    /// A page headed `heading`. The document title is the heading followed by the portal's.
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            crumbs: vec![],
            nav: None,
        }
    }

    /// Marks the nav link to `href` as the current one. For a page whose own path isn't under
    /// the link it belongs to, like `/databases/{name}` reached from a link to `/`.
    pub fn nav(mut self, href: impl Into<String>) -> Self {
        self.nav = Some(href.into());
        self
    }

    /// Adds a breadcrumb before the heading, without a link.
    pub fn crumb(mut self, label: impl Into<String>) -> Self {
        self.crumbs.push(Crumb {
            label: label.into(),
            href: None,
        });

        self
    }

    /// Adds a breadcrumb before the heading that links to `href` within the portal.
    pub fn crumb_link(mut self, label: impl Into<String>, href: impl Into<String>) -> Self {
        self.crumbs.push(Crumb {
            label: label.into(),
            href: Some(href.into()),
        });

        self
    }
}
