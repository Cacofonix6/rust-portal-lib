use axum::{Router, http::header, routing::get};

const HTMX: &[u8] = include_bytes!("../assets/htmx.min.js");
const PICO: &[u8] = include_bytes!("../assets/pico.min.css");
const PORTAL: &[u8] = include_bytes!("../assets/portal.css");
const PORTAL_JS: &[u8] = include_bytes!("../assets/portal.js");

/// uPlot, under the MIT License; see `assets/uplot/LICENSE`.
const UPLOT_JS: &[u8] = include_bytes!("../assets/uplot/uplot.min.js");
const UPLOT_CSS: &[u8] = include_bytes!("../assets/uplot/uplot.min.css");

/// Barlow, under the SIL Open Font License; see `assets/fonts/OFL.txt`.
const FONTS: [(&str, &[u8]); 5] = [
    (
        "fonts/barlow-400.woff2",
        include_bytes!("../assets/fonts/barlow-400.woff2"),
    ),
    (
        "fonts/barlow-500.woff2",
        include_bytes!("../assets/fonts/barlow-500.woff2"),
    ),
    (
        "fonts/barlow-600.woff2",
        include_bytes!("../assets/fonts/barlow-600.woff2"),
    ),
    (
        "fonts/barlow-semi-condensed-500.woff2",
        include_bytes!("../assets/fonts/barlow-semi-condensed-500.woff2"),
    ),
    (
        "fonts/barlow-semi-condensed-600.woff2",
        include_bytes!("../assets/fonts/barlow-semi-condensed-600.woff2"),
    ),
];

const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";
const WOFF2: &str = "font/woff2";

/// A file the portal serves under `/static/`, vendored so the portal needs no outside network.
pub(crate) struct Asset {
    name: String,
    content_type: &'static str,
    bytes: &'static [u8],
}

impl Asset {
    pub(crate) fn htmx() -> Self {
        Self::new("htmx.min.js", JS, HTMX)
    }

    /// The portal's own script: toasts, and errors for requests that fail outright.
    pub(crate) fn script() -> Self {
        Self::new("portal.js", JS, PORTAL_JS)
    }

    /// uPlot, which `portal.js` draws charts with.
    pub(crate) fn uplot() -> Self {
        Self::new("uplot.min.js", JS, UPLOT_JS)
    }

    pub(crate) fn uplot_css() -> Self {
        Self::new("uplot.min.css", CSS, UPLOT_CSS)
    }

    pub(crate) fn pico() -> Self {
        Self::new("pico.min.css", CSS, PICO)
    }

    pub(crate) fn portal() -> Self {
        Self::new("portal.css", CSS, PORTAL)
    }

    /// The typefaces `portal.css` loads, by URLs relative to it.
    pub(crate) fn fonts() -> impl Iterator<Item = Self> {
        FONTS
            .into_iter()
            .map(|(name, bytes)| Self::new(name, WOFF2, bytes))
    }

    pub(crate) fn stylesheet(name: &str, css: &'static str) -> Self {
        Self::new(name, CSS, css.as_bytes())
    }

    fn new(name: &str, content_type: &'static str, bytes: &'static [u8]) -> Self {
        Self {
            name: name.trim_start_matches('/').into(),
            content_type,
            bytes,
        }
    }

    /// The asset's URL under `base`. It carries a hash of the content, so browsers can cache
    /// it for good and still fetch a new version as soon as it changes.
    pub(crate) fn href(&self, base: &str) -> String {
        format!("{base}/static/{}?v={:016x}", self.name, fnv1a(self.bytes))
    }
}

/// Serves each asset at `/static/{name}`.
pub(crate) fn router<S>(assets: &[Asset]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    assets.iter().fold(Router::new(), |router, asset| {
        let (content_type, bytes) = (asset.content_type, asset.bytes);

        router.route(
            &format!("/static/{}", asset.name),
            get(move || async move {
                (
                    [
                        (header::CONTENT_TYPE, content_type),
                        (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
                    ],
                    bytes,
                )
            }),
        )
    })
}

/// A fast hash, only used to tell versions of an asset apart.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
