use askama::Template;
use axum::{
    Form,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use portal::{Notice, Page, PortalCx};
use serde::Deserialize;

const HEADER_CODE: &str = r#"// This page's own header: a linked crumb, a plain one, then the heading.
cx.page(
    Page::new("Page header")
        .crumb_link("Overview", "/")
        .crumb("Layout"),
    body,
)

// Most pages need only a heading, or a crumb for their nav group.
Page::new("Overview")
Page::new("Jobs").crumb("Work")

// A page whose path isn't under its nav link names the link to mark as current.
Page::new("Grants").nav("/")"#;

const ACCOUNT_CODE: &str = r#"impl PortalAuth for MyAuth {
    type User = MyUser;

    async fn authenticate(&self, request: &Parts) -> anyhow::Result<Outcome<MyUser>> {
        // Allow, Redirect to a sign-in page, or Deny with a status.
    }

    // The name in the menu, and the line beneath it.
    fn account(user: &MyUser) -> Option<Account> {
        Some(Account::new(&user.name).detail(&user.email))
    }

    // A form posting within the portal, or a link to a proxy's logout page.
    fn sign_out(&self) -> Option<SignOut> {
        Some(SignOut::Link("https://auth.example.com/logout".into()))
    }
}"#;

#[derive(Template)]
#[template(path = "layout/page_header.html")]
struct PageHeader {
    header_code: &'static str,
}

pub(crate) async fn page_header(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Page header")
            .crumb_link("Overview", "/")
            .crumb("Layout"),
        PageHeader {
            header_code: HEADER_CODE,
        },
    )
}

#[derive(Template)]
#[template(path = "layout/account_menu.html")]
struct AccountMenu {
    account_code: &'static str,
}

pub(crate) async fn account_menu(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Account menu").crumb("Layout"),
        AccountMenu {
            account_code: ACCOUNT_CODE,
        },
    )
}

const STANDALONE_CODE: &str = r#"// Public pages skip the auth.
let public = Router::new().route("/sign-in", get(sign_in).post(check_sign_in));

let app = Portal::new("Homelab")
    .auth(MyAuth)
    .router_with_public(pages, public);

async fn sign_in(cx: PortalCx) -> Response {
    cx.standalone(Page::new("Sign in"), SignIn::default())
}"#;

#[derive(Template)]
#[template(path = "layout/standalone.html")]
struct Standalone {
    standalone_code: &'static str,
}

pub(crate) async fn standalone(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Standalone pages").crumb("Layout"),
        Standalone {
            standalone_code: STANDALONE_CODE,
        },
    )
}

#[derive(Template, Default)]
#[template(path = "layout/sign_in.html")]
struct SignIn {
    email: String,
    notice: Option<Notice>,
}

pub(crate) async fn sign_in(cx: PortalCx) -> Response {
    cx.standalone(Page::new("Sign in"), SignIn::default())
}

#[derive(Deserialize)]
pub(crate) struct SignInForm {
    email: String,
    password: String,
}

/// Any password but "wrong" will do.
pub(crate) async fn check_sign_in(cx: PortalCx, Form(form): Form<SignInForm>) -> Response {
    if form.password != "wrong" {
        return Redirect::to("/").into_response();
    }

    let body = SignIn {
        email: form.email,
        notice: Some(Notice::alert("Incorrect email or password.")),
    };

    let page = cx.standalone(Page::new("Sign in"), body);

    (StatusCode::UNAUTHORIZED, page).into_response()
}
