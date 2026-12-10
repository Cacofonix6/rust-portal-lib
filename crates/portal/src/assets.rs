use axum::{Router, http::header, routing::get};

const HTMX: &[u8] = include_bytes!("../assets/htmx.min.js");
const PICO: &[u8] = include_bytes!("../assets/pico.min.css");
const PORTAL: &[u8] = include_bytes!("../assets/portal.css");

const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";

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

    pub(crate) fn pico() -> Self {
        Self::new("pico.min.css", CSS, PICO)
    }

    pub(crate) fn portal() -> Self {
        Self::new("portal.css", CSS, PORTAL)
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
