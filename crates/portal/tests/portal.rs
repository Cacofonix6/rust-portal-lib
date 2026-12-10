use std::net::SocketAddr;

use askama::Template;
use axum::{
    Extension, Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, Response, StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use http_body_util::BodyExt;
use portal::{Nav, Notice, Page, Portal, PortalCx, RemoteUser, TrustedHeader};
use tower::ServiceExt;

#[derive(Template)]
#[template(
    source = "<p>Hello {{ who }}</p>{% block list %}<ul id=\"list\"><li>{{ who }}</li></ul>{% endblock %}{% if let Some(n) = notice %}{{ n }}{% endif %}",
    ext = "html",
    blocks = ["list"]
)]
struct Hello {
    who: String,
    notice: Option<Notice>,
}

async fn hello(cx: PortalCx) -> axum::response::Response {
    let body = Hello {
        who: "<world>".into(),
        notice: Some(Notice::alert("Bad <input>")),
    };

    if cx.targets("list") {
        cx.section(body.as_list())
    } else {
        cx.page(Page::new("Hello").crumb_link("Things", "/things"), body)
    }
}

async fn whoami(Extension(user): Extension<RemoteUser>) -> String {
    user.user
}

fn pages() -> Router {
    Router::new()
        .route("/", get(hello))
        .route("/things", get(hello).post(|| async { "posted" }))
        .route("/whoami", get(whoami))
}

fn nav() -> Nav {
    Nav::new()
        .link("Home", "/")
        .group("Stuff", [("Things", "/things")])
}

async fn send(app: Router, request: Request<Body>) -> (StatusCode, Response<Body>, String) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let (parts, body) = response.into_parts();
    let text = String::from_utf8(body.collect().await.unwrap().to_bytes().to_vec()).unwrap();

    (status, Response::from_parts(parts, Body::empty()), text)
}

fn get_req(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn renders_the_page_inside_the_shell() {
    let app = Portal::new("Lab").nav(nav()).router(pages());

    let (status, _, html) = send(app, get_req("/things")).await;

    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<title>Hello – Lab</title>"));
    assert!(html.contains(r#"<a href="/things" aria-current="page">Things</a>"#));
    assert!(html.contains(r#"<a href="/">Home</a>"#));
    assert!(html.contains(r#"<li><a href="/things">Things</a></li>"#));
    assert!(html.contains("<p>Hello &#60;world&#62;</p>"), "{html}");
    assert!(
        html.contains(r#"<p role="alert">Bad &#60;input&#62;</p>"#),
        "{html}"
    );
    assert!(!html.contains("Sign out"));
}

#[tokio::test]
async fn renders_only_the_section_htmx_targets() {
    let app = Portal::new("Lab").router(pages());

    let request = Request::get("/")
        .header("hx-request", "true")
        .header("hx-target", "list")
        .body(Body::empty())
        .unwrap();

    let (status, response, html) = send(app, request).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        html.trim(),
        r#"<ul id="list"><li>&#60;world&#62;</li></ul>"#
    );
    assert_eq!(response.headers()[header::VARY], "HX-Target");
}

#[tokio::test]
async fn puts_links_and_assets_under_the_base_path() {
    let portal = Portal::new("Lab")
        .nav(nav())
        .base_path("/admin/")
        .router(pages());
    let app = Router::new().nest("/admin", portal);

    let (_, _, html) = send(app.clone(), get_req("/admin/things")).await;

    assert!(
        html.contains(r#"<a href="/admin/things" aria-current="page">"#),
        "{html}"
    );
    assert!(html.contains(r#"<li><a href="/admin/things">Things</a></li>"#));
    assert!(html.contains(r#"src="/admin/static/htmx.min.js?v="#));

    let (status, response, _) = send(app, get_req("/admin/static/pico.min.css")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/css; charset=utf-8"
    );
}

#[tokio::test]
async fn serves_extra_stylesheets_after_the_portals() {
    let app = Portal::new("Lab")
        .stylesheet("lab.css", "body { color: red }")
        .router(pages());

    let (_, _, html) = send(app.clone(), get_req("/")).await;

    let portal = html.find("/static/portal.css").unwrap();
    let lab = html.find("/static/lab.css").unwrap();
    assert!(portal < lab);

    let (_, response, css) = send(app, get_req("/static/lab.css")).await;

    assert_eq!(css, "body { color: red }");
    assert!(
        response.headers()[header::CACHE_CONTROL]
            .to_str()
            .unwrap()
            .contains("immutable")
    );
}

#[tokio::test]
async fn refuses_cross_origin_posts() {
    let app = Portal::new("Lab").router(pages());

    let post = |origin: &str| {
        Request::post("/things")
            .header(header::HOST, "lab.local")
            .header(header::ORIGIN, origin)
            .body(Body::empty())
            .unwrap()
    };

    let (status, _, _) = send(app.clone(), post("https://evil.example")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = send(app, post("https://lab.local")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "posted");
}

#[tokio::test]
async fn trusted_header_needs_the_user_header() {
    let app = Portal::new("Lab")
        .auth(TrustedHeader::authelia())
        .router(pages());

    let (status, _, _) = send(app.clone(), get_req("/whoami")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let request = Request::get("/whoami")
        .header("Remote-User", "gus")
        .body(Body::empty())
        .unwrap();

    let (status, _, body) = send(app.clone(), request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "gus");

    // The assets stay public, so the sign-in page of a proxy can still be styled.
    let (status, _, _) = send(app, get_req("/static/portal.css")).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn trusted_header_shows_the_account_menu() {
    let app = Portal::new("Lab")
        .auth(TrustedHeader::authelia().sign_out_url("https://auth.lab/logout"))
        .router(pages());

    let request = Request::get("/")
        .header("Remote-User", "gus")
        .header("Remote-Name", "Gus W")
        .body(Body::empty())
        .unwrap();

    let (_, _, html) = send(app, request).await;

    assert!(html.contains(r#"aria-label="Account: Gus W""#), "{html}");
    assert!(html.contains("<strong>Gus W</strong>"));
    assert!(
        html.contains("<span>gus</span>"),
        "the username is the detail line without an email"
    );

    let avatar = html.split(r#"class="avatar""#).nth(1).unwrap();
    assert_eq!(
        avatar
            .split("</span>")
            .next()
            .unwrap()
            .split('>')
            .nth(1)
            .unwrap()
            .trim(),
        "GW"
    );
    assert!(html.contains(r#"href="https://auth.lab/logout""#));
}

#[tokio::test]
async fn trusted_header_can_require_a_group() {
    let app = Portal::new("Lab")
        .auth(TrustedHeader::authelia().require_group("admins"))
        .router(pages());

    let request = |groups: &str| {
        Request::get("/whoami")
            .header("Remote-User", "gus")
            .header("Remote-Groups", groups)
            .body(Body::empty())
            .unwrap()
    };

    let (status, _, _) = send(app.clone(), request("users, dev")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = send(app, request("users, admins")).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn trusted_header_can_require_the_proxy() {
    let app = Portal::new("Lab")
        .auth(TrustedHeader::authelia().trust_proxy("10.0.0.0/24"))
        .router(pages());

    let from = |peer: &str| {
        let mut request = Request::get("/whoami")
            .header("Remote-User", "gus")
            .body(Body::empty())
            .unwrap();

        if !peer.is_empty() {
            let addr: SocketAddr = peer.parse().unwrap();
            request.extensions_mut().insert(ConnectInfo(addr));
        }

        request
    };

    let (status, _, _) = send(app.clone(), from("192.168.1.9:5000")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = send(app.clone(), from("10.0.0.5:5000")).await;
    assert_eq!(status, StatusCode::OK);

    // Without the peer address the guard cannot check, so it fails closed.
    let (status, _, _) = send(app, from("")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn portal_cx_outside_the_portal_is_an_error() {
    let app: Router = Router::new().route("/", get(hello));

    let response = app.oneshot(get_req("/")).await.unwrap().into_response();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn refusing_htmx_swaps_nothing_and_says_why() {
    let app = Portal::new("Lab")
        .auth(TrustedHeader::authelia())
        .router(pages());

    let request = Request::get("/whoami")
        .header("hx-request", "true")
        .body(Body::empty())
        .unwrap();

    let (status, response, _) = send(app, request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.headers()["hx-reswap"], "none");

    let trigger = response.headers()["hx-trigger"].to_str().unwrap();
    assert!(trigger.contains(r#""kind":"error""#), "{trigger}");
    assert!(trigger.contains("signed out"), "{trigger}");
}

#[tokio::test]
async fn no_auth_has_no_account_menu() {
    let app = Portal::new("Lab").router(pages());

    let (_, _, html) = send(app, get_req("/")).await;

    assert!(!html.contains(r#"class="account""#));
}

#[tokio::test]
async fn the_shell_has_the_toast_region_and_script() {
    let app = Portal::new("Lab").router(pages());

    let (_, _, html) = send(app.clone(), get_req("/")).await;

    assert!(html.contains(r#"<div id="toasts" class="toasts" hx-preserve aria-live="polite">"#));
    assert!(html.contains(r#"src="/static/portal.js?v="#));

    let (status, _, _) = send(app, get_req("/static/portal.js")).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn on_phones_the_menu_button_opens_the_sidebar() {
    let app = Portal::new("Lab").router(pages());

    let (_, _, html) = send(app, get_req("/")).await;

    assert!(html.contains(r#"<aside id="portal-nav" popover>"#));
    assert!(html.contains(r#"class="menu-button" popovertarget="portal-nav" aria-label="Menu""#));
    assert!(html.contains(
        r#"popovertarget="portal-nav" popovertargetaction="hide" aria-label="Close menu""#
    ));
}

#[tokio::test]
async fn the_sidebar_has_a_theme_switch_applied_before_paint() {
    let app = Portal::new("Lab").router(pages());

    let (_, _, html) = send(app, get_req("/")).await;

    let head = html.split("</head>").next().unwrap();
    assert!(head.contains(r#"localStorage.getItem("portal-theme")"#));
    for value in ["system", "light", "dark"] {
        assert!(html.contains(&format!(
            r#"<input type="radio" name="portal-theme" value="{value}">"#
        )));
    }
}

#[tokio::test]
async fn the_shell_loads_uplot_before_the_portal_script() {
    let app = Portal::new("Lab").charts().router(pages());

    let (_, _, html) = send(app.clone(), get_req("/")).await;

    let uplot = html
        .find("/static/uplot.min.js?v=")
        .expect("uPlot's script");
    let portal = html
        .find("/static/portal.js?v=")
        .expect("the portal's script");
    assert!(uplot < portal);
    assert!(html.contains("/static/uplot.min.css?v="));

    for path in ["/static/uplot.min.js", "/static/uplot.min.css"] {
        let (status, _, _) = send(app.clone(), get_req(path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn without_charts_there_is_no_uplot() {
    let app = Portal::new("Lab").router(pages());

    let (_, _, html) = send(app.clone(), get_req("/")).await;
    assert!(!html.contains("uplot"));

    let (status, _, _) = send(app, get_req("/static/uplot.min.js")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn public_pages_skip_the_auth() {
    let public = Router::new().route(
        "/sign-in",
        get(|cx: PortalCx| async move {
            cx.standalone(
                Page::new("Sign in"),
                Hello {
                    who: "you".into(),
                    notice: None,
                },
            )
        })
        .post(|| async { "signed in" }),
    );

    let app = Portal::new("Lab")
        .nav(nav())
        .auth(TrustedHeader::authelia())
        .router_with_public(pages(), public);

    let (status, _, _) = send(app.clone(), get_req("/")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, html) = send(app.clone(), get_req("/sign-in")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<title>Sign in – Lab</title>"), "{html}");
    assert!(html.contains("<h1>Sign in</h1>"));
    assert!(html.contains("<p>Hello you</p>"));
    assert!(html.contains("/static/portal.css?v="));
    assert!(!html.contains("<aside"));
    assert!(!html.contains(r#"class="account""#));

    let forged = Request::post("/sign-in")
        .header(header::HOST, "lab.example")
        .header(header::ORIGIN, "http://elsewhere.example")
        .body(Body::empty())
        .unwrap();

    let (status, _, _) = send(app, forged).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_page_can_name_its_nav_link() {
    let pages = Router::new().route(
        "/elsewhere",
        get(|cx: PortalCx| async move {
            cx.page(
                Page::new("Elsewhere").nav("/"),
                Hello {
                    who: "you".into(),
                    notice: None,
                },
            )
        }),
    );

    let app = Portal::new("Lab").nav(nav()).router(pages);

    let (_, _, html) = send(app, get_req("/elsewhere")).await;

    assert!(html.contains(r#"<a href="/" aria-current="page">Home</a>"#));
}
