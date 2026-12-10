use axum::http::request::Parts;
use portal::{Account, Outcome, PortalAuth, SignOut};

/// Signs every visitor in as the same sample user, so the demo shows the account menu without
/// an auth proxy in front. It is also the smallest example of a service's own `PortalAuth`.
pub(crate) struct DemoAuth;

/// The sample user handlers receive, through `Extension<DemoUser>`.
#[derive(Clone)]
pub(crate) struct DemoUser {
    name: &'static str,
    email: &'static str,
}

impl PortalAuth for DemoAuth {
    type User = DemoUser;

    async fn authenticate(&self, _request: &Parts) -> anyhow::Result<Outcome<DemoUser>> {
        Ok(Outcome::Allow(DemoUser {
            name: "Gus Walsh",
            email: "gus@lab.example",
        }))
    }

    fn account(user: &DemoUser) -> Option<Account> {
        Some(Account::new(user.name).detail(user.email))
    }

    /// There is nothing to sign out of, so the link goes back to the overview.
    fn sign_out(&self) -> Option<SignOut> {
        Some(SignOut::Link("/".into()))
    }
}
