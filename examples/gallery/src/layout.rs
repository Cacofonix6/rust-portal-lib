use askama::Template;
use axum::response::Response;
use portal::{Page, PortalCx};

const HEADER_CODE: &str = r#"// This page's own header: a linked crumb, a plain one, then the heading.
cx.page(
    Page::new("Page header")
        .crumb_link("Overview", "/")
        .crumb("Layout"),
    body,
)

// Most pages need only a heading, or a crumb for their nav group.
Page::new("Overview")
Page::new("Jobs").crumb("Work")"#;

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
