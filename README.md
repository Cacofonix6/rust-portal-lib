# rust-portal-lib

A general server-rendered library for easily making admin portals in Rust services, built on
axum, Askama, htmx and Pico. Everything is vendored, so a portal needs no outside network.

- `crates/portal`: the library
- `examples/gallery`: every component, working, with the code to use it; built as a downstream crate would build a portal

## Using it

Each page renders only its own content. Askama can't extend a layout from another crate, so
`PortalCx::page` wraps the content in the portal's shell (head, sidebar, breadcrumbs):

```rust
#[derive(Template)]
#[template(path = "jobs.html", blocks = ["jobs"])]
struct Jobs { jobs: Vec<Job>, notice: Option<Notice> }

async fn page(State(state): State<AppState>, cx: PortalCx) -> Response {
    let body = Jobs { jobs: state.jobs().await, notice: None };

    if cx.targets("jobs") {
        cx.section(body.as_jobs()) // htmx swapping #jobs: the block alone
    } else {
        cx.page(Page::new("Jobs").crumb("Work"), body)
    }
}

let app = Portal::new("Homelab")
    .nav(Nav::new().link("Overview", "/").group("Work", [("Jobs", "/jobs")]))
    .auth(TrustedHeader::authelia().require_group("admins"))
    .router(pages);
```

`Portal::router` wraps the pages in the auth guard and a same-origin check for
state-changing requests, and serves the assets under `/static/`.

## Auth

- `NoAuth`: everyone gets in. For portals only reachable from a trusted network.
- `TrustedHeader`: trusts an auth proxy such as Authelia to say who signed in
  (`Remote-User`, `Remote-Name`, `Remote-Email`, `Remote-Groups`). Use `trust_proxy` to
  refuse requests that didn't come through the proxy.
- Implement `PortalAuth` for anything else.

## Running the gallery

```sh
cargo run -p portal-gallery                       # open http://127.0.0.1:3000, signed in as a sample user
PORTAL_AUTH=none cargo run -p portal-gallery      # NoAuth: no account menu
PORTAL_AUTH=authelia cargo run -p portal-gallery  # needs a Remote-User header
PORTAL_ADDR=100.x.y.z:3000 cargo run -p portal-gallery  # listen on another address, e.g. Tailscale
```
