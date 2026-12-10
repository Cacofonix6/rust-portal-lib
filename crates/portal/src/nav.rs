/// The portal's sidebar: groups of links, each to a page within the portal.
///
/// Hrefs are relative to the portal, so they stay the same when it is nested under a base
/// path. The link the request's path falls under is marked as the current page.
#[derive(Clone, Default)]
pub struct Nav {
    groups: Vec<Group>,
}

#[derive(Clone)]
struct Group {
    label: Option<String>,
    links: Vec<Link>,
}

#[derive(Clone)]
struct Link {
    label: String,
    href: String,
}

/// A group as the shell renders it.
pub(crate) struct GroupView<'a> {
    pub(crate) label: Option<&'a str>,
    pub(crate) links: Vec<LinkView<'a>>,
}

/// A link as the shell renders it, with its href under the base path.
pub(crate) struct LinkView<'a> {
    pub(crate) label: &'a str,
    pub(crate) href: String,
    pub(crate) current: bool,
}

impl Nav {
    /// An empty nav, to add links and groups to in the order they appear.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a labelled group of `(label, href)` links.
    pub fn group<'a>(
        mut self,
        label: impl Into<String>,
        links: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Self {
        self.groups.push(Group {
            label: Some(label.into()),
            links: links.into_iter().map(Link::from).collect(),
        });

        self
    }

    /// Adds a link outside any group. Links added one after another share an unlabelled group.
    pub fn link(mut self, label: impl Into<String>, href: impl Into<String>) -> Self {
        let link = Link {
            label: label.into(),
            href: href.into(),
        };

        match self.groups.last_mut() {
            Some(group) if group.label.is_none() => group.links.push(link),
            _ => self.groups.push(Group {
                label: None,
                links: vec![link],
            }),
        }

        self
    }

    /// The groups to render for a request to `path`, with hrefs under `base`.
    pub(crate) fn view(&self, base: &str, path: &str) -> Vec<GroupView<'_>> {
        let current = self.current(path);

        self.groups
            .iter()
            .enumerate()
            .map(|(g, group)| GroupView {
                label: group.label.as_deref(),
                links: group
                    .links
                    .iter()
                    .enumerate()
                    .map(|(l, link)| LinkView {
                        label: &link.label,
                        href: format!("{base}{}", link.href),
                        current: current == Some((g, l)),
                    })
                    .collect(),
            })
            .collect()
    }

    /// The link whose href is the longest one `path` falls under. `/` only matches itself, so
    /// it is not current on every page.
    fn current(&self, path: &str) -> Option<(usize, usize)> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(g, group)| {
                group
                    .links
                    .iter()
                    .enumerate()
                    .map(move |(l, link)| ((g, l), link.href.as_str()))
            })
            .filter(|(_, href)| under(path, href))
            .max_by_key(|(_, href)| href.len())
            .map(|(position, _)| position)
    }
}

impl From<(&str, &str)> for Link {
    fn from((label, href): (&str, &str)) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

/// Whether `path` is `href` itself or a page beneath it.
fn under(path: &str, href: &str) -> bool {
    let href = href.trim_end_matches('/');

    if href.is_empty() {
        return path == "/" || path.is_empty();
    }

    path.strip_prefix(href)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nav() -> Nav {
        Nav::new()
            .link("Overview", "/")
            .group("Jobs", [("All", "/jobs"), ("Failed", "/jobs/failed")])
    }

    fn current(path: &str) -> Option<String> {
        nav()
            .view("", path)
            .into_iter()
            .flat_map(|group| group.links)
            .find(|link| link.current)
            .map(|link| link.href)
    }

    #[test]
    fn root_matches_only_itself() {
        assert_eq!(current("/").as_deref(), Some("/"));
        assert_eq!(current("/settings"), None);
    }

    #[test]
    fn longest_href_wins() {
        assert_eq!(current("/jobs").as_deref(), Some("/jobs"));
        assert_eq!(current("/jobs/42").as_deref(), Some("/jobs"));
        assert_eq!(current("/jobs/failed/7").as_deref(), Some("/jobs/failed"));
    }

    #[test]
    fn prefix_must_end_at_a_segment() {
        assert_eq!(current("/jobsite"), None);
    }

    #[test]
    fn hrefs_go_under_the_base() {
        let hrefs: Vec<_> = nav()
            .view("/admin", "/")
            .into_iter()
            .flat_map(|group| group.links)
            .map(|link| link.href)
            .collect();

        assert_eq!(hrefs, ["/admin/", "/admin/jobs", "/admin/jobs/failed"]);
    }

    #[test]
    fn consecutive_links_share_a_group() {
        let nav = Nav::new().link("A", "/a").link("B", "/b");

        assert_eq!(nav.groups.len(), 1);
    }
}
