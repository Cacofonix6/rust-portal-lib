use std::net::{IpAddr, SocketAddr};

use anyhow::bail;
use axum::{
    extract::ConnectInfo,
    http::{HeaderMap, HeaderName, StatusCode, request::Parts},
};
use ipnet::IpNet;

use crate::auth::{Account, Outcome, PortalAuth, SignOut};

/// Trusts an auth proxy in front of the service, such as Authelia, to say who signed in.
///
/// The proxy authenticates every request and passes the user on in headers. Anyone who can
/// reach the service without going through the proxy can send those headers themselves, so
/// either make sure the proxy is the only way in, or name the proxy's addresses with
/// [`trust_proxy`](Self::trust_proxy) so requests from anywhere else are refused.
#[derive(Clone, Debug)]
pub struct TrustedHeader {
    user: HeaderName,
    name: Option<HeaderName>,
    email: Option<HeaderName>,
    groups: Option<HeaderName>,
    required_groups: Vec<String>,
    proxies: Vec<IpNet>,
    sign_out: Option<String>,
}

/// The user an auth proxy signed in, added to each request [`TrustedHeader`] lets through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteUser {
    /// The username, from the user header.
    pub user: String,

    /// The display name, when the proxy sends one.
    pub name: Option<String>,

    /// The email address, when the proxy sends one.
    pub email: Option<String>,

    /// The groups the user belongs to; empty when the proxy sends none.
    pub groups: Vec<String>,
}

impl TrustedHeader {
    /// Trusts `user_header` alone to name the signed-in user.
    ///
    /// # Panics
    ///
    /// When `user_header` is not a valid header name.
    pub fn new(user_header: &str) -> Self {
        Self {
            user: header(user_header),
            name: None,
            email: None,
            groups: None,
            required_groups: vec![],
            proxies: vec![],
            sign_out: None,
        }
    }

    /// The headers Authelia sends: `Remote-User`, `Remote-Name`, `Remote-Email` and
    /// `Remote-Groups`.
    pub fn authelia() -> Self {
        Self::new("Remote-User")
            .name_header("Remote-Name")
            .email_header("Remote-Email")
            .groups_header("Remote-Groups")
    }

    /// Reads the user's display name from this header.
    pub fn name_header(mut self, header_name: &str) -> Self {
        self.name = Some(header(header_name));
        self
    }

    /// Reads the user's email from this header.
    pub fn email_header(mut self, header_name: &str) -> Self {
        self.email = Some(header(header_name));
        self
    }

    /// Reads the user's groups, separated by commas, from this header.
    pub fn groups_header(mut self, header_name: &str) -> Self {
        self.groups = Some(header(header_name));
        self
    }

    /// Lets only members of `group` in. Called more than once, any of the groups will do.
    pub fn require_group(mut self, group: impl Into<String>) -> Self {
        self.required_groups.push(group.into());
        self
    }

    /// Trusts the headers only on requests from `proxy`, an address or network such as
    /// `"10.0.0.5"` or `"10.0.0.0/24"`. Called more than once, any of them will do.
    ///
    /// The service must then be served with `into_make_service_with_connect_info`, so the
    /// guard can see where each request came from.
    ///
    /// # Panics
    ///
    /// When `proxy` is neither an IP address nor a network.
    pub fn trust_proxy(mut self, proxy: &str) -> Self {
        let net = proxy
            .parse::<IpNet>()
            .or_else(|_| proxy.parse::<IpAddr>().map(IpNet::from))
            .unwrap_or_else(|_| panic!("{proxy:?} is not an IP address or network"));

        self.proxies.push(net);
        self
    }

    /// Offers a link to the proxy's logout page in the sidebar.
    pub fn sign_out_url(mut self, url: impl Into<String>) -> Self {
        self.sign_out = Some(url.into());
        self
    }

    /// Whether the request came from a trusted proxy, when any are named.
    fn came_through_proxy(&self, request: &Parts) -> anyhow::Result<bool> {
        if self.proxies.is_empty() {
            return Ok(true);
        }

        let Some(ConnectInfo(peer)) = request.extensions.get::<ConnectInfo<SocketAddr>>() else {
            bail!(
                "TrustedHeader names trusted proxies, but the request has no peer address; \
                 serve the router with `into_make_service_with_connect_info::<SocketAddr>()`"
            );
        };

        Ok(self.proxies.iter().any(|net| net.contains(&peer.ip())))
    }
}

impl PortalAuth for TrustedHeader {
    type User = RemoteUser;

    async fn authenticate(&self, request: &Parts) -> anyhow::Result<Outcome<RemoteUser>> {
        if !self.came_through_proxy(request)? {
            return Ok(Outcome::Deny(StatusCode::FORBIDDEN));
        }

        let headers = &request.headers;

        let Some(user) = value(headers, Some(&self.user)) else {
            return Ok(Outcome::Deny(StatusCode::UNAUTHORIZED));
        };

        let groups: Vec<String> = value(headers, self.groups.as_ref())
            .map(|groups| {
                groups
                    .split(',')
                    .map(str::trim)
                    .filter(|group| !group.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();

        let member = self.required_groups.is_empty()
            || self
                .required_groups
                .iter()
                .any(|required| groups.contains(required));

        if !member {
            return Ok(Outcome::Deny(StatusCode::FORBIDDEN));
        }

        Ok(Outcome::Allow(RemoteUser {
            user,
            name: value(headers, self.name.as_ref()),
            email: value(headers, self.email.as_ref()),
            groups,
        }))
    }

    /// Shown by name, or by username without one, with their email beneath when there is
    /// one, or else their username.
    fn account(user: &RemoteUser) -> Option<Account> {
        let account = Account::new(user.name.as_ref().unwrap_or(&user.user));

        let detail = match (&user.email, &user.name) {
            (Some(email), _) => Some(email),
            (None, Some(_)) => Some(&user.user),
            (None, None) => None,
        };

        Some(match detail {
            Some(detail) => account.detail(detail),
            None => account,
        })
    }

    fn sign_out(&self) -> Option<SignOut> {
        self.sign_out.clone().map(SignOut::Link)
    }
}

/// Parses a header name given in any case.
fn header(name: &str) -> HeaderName {
    HeaderName::try_from(name).unwrap_or_else(|_| panic!("{name:?} is not a valid header name"))
}

/// The header's trimmed value, when it is present, readable and not empty.
fn value(headers: &HeaderMap, name: Option<&HeaderName>) -> Option<String> {
    headers
        .get(name?)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
