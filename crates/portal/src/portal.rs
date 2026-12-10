use std::sync::Arc;

use axum::{Extension, Router, middleware};

use crate::{
    assets::{self, Asset},
    auth::{NoAuth, PortalAuth, SignOut},
    cable::Cable,
    middleware::{Guard, require, same_origin},
    nav::Nav,
};

/// Describes a portal, then wraps a service's pages in it with [`router`](Self::router).
///
/// ```no_run
/// # use axum::{Router, routing::get};
/// # use portal::{Nav, Portal, TrustedHeader};
/// # async fn overview() {}
/// let pages = Router::new().route("/", get(overview));
///
/// let app: Router = Portal::new("Homelab")
///     .nav(Nav::new().link("Overview", "/"))
///     .auth(TrustedHeader::authelia())
///     .router(pages);
/// ```
pub struct Portal<A = NoAuth> {
    title: String,
    base: String,
    nav: Nav,
    cable: Cable,
    auth: A,
    stylesheets: Vec<Asset>,
    charts: bool,
}

/// What every page of a portal shares, added to each request for [`PortalCx`](crate::PortalCx).
pub(crate) struct Shared {
    pub(crate) title: String,
    pub(crate) base: String,
    pub(crate) nav: Nav,
    pub(crate) cable: &'static str,
    pub(crate) scripts: Vec<String>,
    pub(crate) stylesheets: Vec<String>,

    /// Where the account menu's sign-out form posts, under the base path.
    pub(crate) sign_out_post: Option<String>,

    /// Where the account menu's sign-out link goes.
    pub(crate) sign_out_link: Option<String>,
}

impl Portal {
    /// A portal titled `title`, open to everyone until [`auth`](Self::auth) says otherwise.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            base: String::new(),
            nav: Nav::new(),
            cable: Cable::default(),
            auth: NoAuth,
            stylesheets: vec![],
            charts: false,
        }
    }
}

impl<A: PortalAuth> Portal<A> {
    /// The sidebar's links. The longest one matching the current path is marked as current.
    pub fn nav(mut self, nav: Nav) -> Self {
        self.nav = nav;
        self
    }

    /// The colour that marks this portal. Coral unless set.
    pub fn accent(mut self, cable: Cable) -> Self {
        self.cable = cable;
        self
    }

    /// The path the portal's router is nested at, such as `/admin`. Links, redirects and
    /// assets are put under it; routes and nav hrefs stay relative to the portal.
    pub fn base_path(mut self, base: impl Into<String>) -> Self {
        let base = base.into();
        let base = base.trim_matches('/');

        self.base = if base.is_empty() {
            String::new()
        } else {
            format!("/{base}")
        };

        self
    }

    /// Serves `css` at `/static/{name}` and links it after the portal's own styles, so it can
    /// override them.
    pub fn stylesheet(mut self, name: &str, css: &'static str) -> Self {
        self.stylesheets.push(Asset::stylesheet(name, css));
        self
    }

    /// Loads uPlot, so the portal's pages can draw [`Chart`](crate::Chart)s. Portals without
    /// charts leave it out and skip the download.
    pub fn charts(mut self) -> Self {
        self.charts = true;
        self
    }

    /// Lets visitors in with `auth` instead.
    pub fn auth<B: PortalAuth>(self, auth: B) -> Portal<B> {
        Portal {
            title: self.title,
            base: self.base,
            nav: self.nav,
            cable: self.cable,
            auth,
            stylesheets: self.stylesheets,
            charts: self.charts,
        }
    }

    /// Wraps `pages` in the portal. Every page needs the auth to let it in, every
    /// state-changing request must come from the portal's own origin, and the assets are
    /// served under `/static/`.
    pub fn router<S>(self, pages: Router<S>) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        self.router_with_public(pages, Router::new())
    }

    /// Wraps `pages` as [`router`](Self::router) does, beside `public` pages that skip the
    /// auth and so are open to everyone. For the pages that let visitors in, such as sign-in;
    /// render those with [`PortalCx::standalone`](crate::PortalCx::standalone).
    ///
    /// Public pages still get the same-origin check.
    pub fn router_with_public<S>(self, pages: Router<S>, public: Router<S>) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        let base = self.base;

        let (sign_out_post, sign_out_link) = match self.auth.sign_out() {
            Some(SignOut::Post(path)) => (Some(format!("{base}{path}")), None),
            Some(SignOut::Link(url)) => (None, Some(url)),
            None => (None, None),
        };

        let mut scripts = vec![Asset::htmx()];
        let mut assets = vec![Asset::pico()];
        if self.charts {
            scripts.push(Asset::uplot());
            assets.push(Asset::uplot_css());
        }
        scripts.push(Asset::script());
        assets.push(Asset::portal());
        assets.extend(self.stylesheets);

        let shared = Shared {
            title: self.title,
            nav: self.nav,
            cable: self.cable.name(),
            scripts: scripts.iter().map(|script| script.href(&base)).collect(),
            stylesheets: assets.iter().map(|asset| asset.href(&base)).collect(),
            sign_out_post,
            sign_out_link,
            base: base.clone(),
        };

        assets.extend(scripts);
        assets.extend(Asset::fonts());

        let guard = Guard {
            auth: Arc::new(self.auth),
            base: base.into(),
        };

        Router::new()
            .merge(pages.route_layer(middleware::from_fn_with_state(guard, require::<A>)))
            .merge(public)
            .merge(assets::router(&assets))
            .layer(middleware::from_fn(same_origin))
            .layer(Extension(Arc::new(shared)))
    }
}
