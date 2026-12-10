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

The sidebar link a page falls under is marked as current by its path. A page that lives
somewhere else names its link: `Page::new("Grants").nav("/")`.

## Telling the user how it went

- `Notice` sits in the page, next to the form it answers. Use it for things the user fixes
  right there, like a hostname with a space in it.
- `Toast` pops up in the corner: `info`, `success`, `warning` or `error`. Use it for outcomes
  that have no place on the page. Return it alone to swap nothing, or alongside a section:

```rust
async fn delete(cx: PortalCx, /* … */) -> Result<impl IntoResponse, PortalError> {
    state.delete(id).await?;
    Ok((Toast::success("Deleted the job."), cx.section(body.as_jobs())))
}
```

Requests that fail outright, with a 500 or no answer at all, show an error toast without the
service doing anything. The gallery's Feedback pages show each of these working.

## Charts

Charts over time are drawn in the browser with uPlot (vendored, MIT). Turn them on with
`Portal::charts()`, which loads uPlot's 51 KB; portals without charts skip it. A handler
returns the data as a `Chart`, and the page has a figure pointing at it:

```rust
async fn cpu() -> Chart {
    Chart::over_time(times) // Unix seconds, oldest first
        .unit("%")
        .range(0.0, 100.0)
        .series(Series::line("forge", forge))
        .series(Series::line("nas", nas))
}
```

```html
<figure class="chart" data-src="/hosts/cpu.json" data-refresh="10">
  <figcaption>CPU by host, last 30 minutes</figcaption>
</figure>
```

Drag across a chart to zoom in; double-click or Reset zoom goes back, and a refresh keeps the
zoom. Each chart has a read-out under the pointer, a legend for two or more series, its data
as a table, and colours from the theme. Series are lines, shaded areas or bars, all on one y
axis; put measures in different units in separate charts. The gallery's Charts page shows each.

## Styling

Pages are plain HTML styled by Pico, so forms, tables and buttons look right as they are. The
portal adds a few classes for what Pico doesn't cover:

| Class | For |
|---|---|
| `td.actions` | a table cell of row buttons, compact and to the right |
| `th.num`, `td.num` | a column of figures, right-aligned |
| `.led[data-state=info\|ok\|warn\|fail]` | a status light before its label |
| `button.danger`, `button.danger.outline` | a destructive action, in red |
| `.muted` | secondary text |
| `.table-scroll` | a box a wide table scrolls sideways in; added to every table for you |

Each portal has an accent colour (`Cable`), coral unless set. It underlines the current page
and colours the phone menu button. Give each service its own, so portals open side by side
are told apart:

```rust
Portal::new("Media")
    .accent(Cable::Blue)
    .stylesheet("media.css", include_str!("../assets/media.css")) // linked after the portal's own
```

## Phones and themes

The shell needs nothing from a service to work on a phone. Below tablet width the sidebar
becomes a sheet that slides up from a round menu button in the bottom corner, and wide tables
scroll inside their own box rather than the page. A switch at the foot of the sidebar picks the
system, light or dark theme, remembered in the browser and applied before the page draws.

## Auth

- `NoAuth`: everyone gets in. For portals only reachable from a trusted network.
- `TrustedHeader`: trusts an auth proxy such as Authelia to say who signed in
  (`Remote-User`, `Remote-Name`, `Remote-Email`, `Remote-Groups`). Use `trust_proxy` to
  refuse requests that didn't come through the proxy.
- Implement `PortalAuth` for anything else.

Pages that let visitors in, such as sign-in, can't need auth themselves. Give them to
`router_with_public`, and render them with `standalone`, which has the portal's styles but no
sidebar:

```rust
let public = Router::new().route("/sign-in", get(sign_in).post(check));
let app = Portal::new("Homelab").auth(MyAuth).router_with_public(pages, public);

async fn sign_in(cx: PortalCx) -> Response {
    cx.standalone(Page::new("Sign in"), SignIn::default())
}
```

When the auth knows who signed in (`PortalAuth::account`) or how to sign out
(`PortalAuth::sign_out`), an avatar in the top corner opens a menu with both. `TrustedHeader`
fills it from the proxy's headers; with `NoAuth` there is no menu.

## Running the gallery

```sh
cargo run -p portal-gallery                       # open http://127.0.0.1:3000, signed in as a sample user
PORTAL_AUTH=none cargo run -p portal-gallery      # NoAuth: no account menu
PORTAL_AUTH=authelia cargo run -p portal-gallery  # needs a Remote-User header
PORTAL_ADDR=100.x.y.z:3000 cargo run -p portal-gallery  # listen on another address, e.g. Tailscale
```

## License

MIT; see [LICENSE](LICENSE). The bundled files keep their own licences: htmx (BSD Zero
Clause), Pico (MIT), uPlot (MIT, `crates/portal/assets/uplot/LICENSE`) and the Barlow fonts
(SIL Open Font License, `crates/portal/assets/fonts/OFL.txt`).
