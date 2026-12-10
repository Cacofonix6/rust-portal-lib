use axum::http::request::Parts;

use crate::auth::{Outcome, PortalAuth};

/// Lets every request in. For portals that are only reachable from a trusted network, or that
/// sit behind a proxy which does its own access control without passing on who signed in.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoAuth;

impl PortalAuth for NoAuth {
    type User = ();

    async fn authenticate(&self, _request: &Parts) -> anyhow::Result<Outcome<()>> {
        Ok(Outcome::Allow(()))
    }
}
